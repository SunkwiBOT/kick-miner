use std::net::IpAddr;
use std::time::Duration;

use super::http::{socket_error, KickClient, Socket};
use super::settings::WatchIntervalCache;
use super::types::unwrap_data;
use super::{VIEWER_SOCKET_URL, WEBSOCKETS_ORIGIN, WEB_ORIGIN};
use crate::api::WatchSocketHost;
use crate::error::{Error, Result};
use crate::requests::RequestKind;
use futures_util::{SinkExt, StreamExt};
use miner_kit::pace::spread_retry;
use reqwest_websocket::Message;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio::time::{Instant, Interval, MissedTickBehavior};
use tokio_util::sync::CancellationToken;

// ! Periodic (not one-shot) is required for drop progress to accrue over a
// pure-WS connection. Interval itself read from a real session: the client
// sends `channel_handshake` every 15.000 s exactly.
pub const HANDSHAKE_INTERVAL: Duration = Duration::from_secs(15);
pub const PING_INTERVAL: Duration = Duration::from_secs(30);
pub const SILENCE_TIMEOUT: Duration = Duration::from_secs(90);
const BACKOFF_MIN_SECS: u64 = 5;
const BACKOFF_MAX_SECS: u64 = 120;
pub const STEADY_AFTER: Duration = Duration::from_secs(60);

pub async fn fetch_viewer_token(client: &KickClient, channel_id: u64) -> Result<String> {
    let address = format!("{WEBSOCKETS_ORIGIN}/viewer/v1/token");
    let body = client
        .get_with_headers(
            &address,
            &[
                ("X-Chatroom", channel_id.to_string()),
                ("X-User-Id", client.user_id.to_string()),
            ],
        )
        .await?;

    super::types::text(&unwrap_data(&body)["token"])
        .ok_or_else(|| Error::InvalidResponse("viewer token missing".into()))
}

// ! The `vod_id` the real client sends in `tracking.user.watch.livestream` is
// the live session's id from this endpoint (`data.livestream.id`, the same
// one in its `/stream/{id}/playback` and `/livestreams/{id}/viewer-count`
// calls): with a random value Kick never credited a
// minute, with this one a real browser's watch credits right away.
async fn fetch_vod_id(client: &KickClient, slug: &str) -> Result<Option<String>> {
    let body = client
        .get(&format!("{WEB_ORIGIN}/api/v1/channels/{slug}/livestream"))
        .await?;

    vod_id_from(&body)
}

// ! None when the answer names no live, as once its stream has ended.
pub fn vod_id_from(body: &Value) -> Result<Option<String>> {
    let live = &unwrap_data(body)["livestream"];

    if live.is_null() {
        return Ok(None);
    }

    super::types::text(&live["id"])
        .map(Some)
        .ok_or_else(|| Error::InvalidResponse("livestream id missing".into()))
}

async fn open_socket(client: &KickClient, channel_id: u64) -> Result<Socket> {
    let token = fetch_viewer_token(client, channel_id).await?;

    client
        .http
        .connect_socket(
            &format!("{VIEWER_SOCKET_URL}?token={token}"),
            client.account_id.as_deref(),
            RequestKind::ViewerSocket,
            "viewer socket",
        )
        .await
}

pub fn handshake_message(channel_id: u64) -> String {
    json!({
        "type": "channel_handshake",
        "data": { "message": { "channelId": channel_id } },
    })
    .to_string()
}

pub fn ping_message() -> &'static str {
    r#"{"type":"ping"}"#
}

// ! The bare `{}` server heartbeat: the real client echoes exactly this,
// not a `{"type":"pong"}` or similar.
pub fn heartbeat_echo() -> &'static str {
    "{}"
}

pub fn tracking_message(channel_id: u64, livestream_id: u64, vod_id: &str) -> String {
    json!({
        "type": "user_event",
        "data": {
            "message": {
                "name": "tracking.user.watch.livestream",
                "channel_id": channel_id,
                "livestream_id": livestream_id,
                "vod_id": vod_id,
            },
        },
    })
    .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncomingMessage {
    Pong,
    HandshakeAck,
    // ! A bare `{}` sent by the server every 25.000 s, live-verified: the
    // real client echoes `{}` back in the same tick, which the server's own
    // liveness check for the connection appears to require.
    Heartbeat,
    Error(String),
    Other,
}

pub fn parse_incoming(text: &str) -> IncomingMessage {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return IncomingMessage::Other;
    };

    if value.as_object().is_some_and(serde_json::Map::is_empty) {
        return IncomingMessage::Heartbeat;
    }

    match value["type"].as_str() {
        Some("pong") => IncomingMessage::Pong,
        Some("channel_handshake") => IncomingMessage::HandshakeAck,
        Some("error") => IncomingMessage::Error(
            value["data"]["message"]
                .as_str()
                .unwrap_or("unknown")
                .to_owned(),
        ),
        _ => IncomingMessage::Other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    Handshake,
    Ping,
    Tracking,
}

// ! Three independent timers plus a silence watchdog: handshake and ping
// are fixed, tracking reads Kick's own server-configurable interval
// (`WatchIntervalCache`). Pure timer logic, no socket I/O, so it is
// directly testable with `tokio::time` paused.
pub struct WatchCadence {
    handshake: Interval,
    ping: Interval,
    tracking: Interval,
    last_received: Instant,
}

impl WatchCadence {
    pub fn new(now: Instant, tracking_interval: Duration) -> Self {
        let mut handshake = tokio::time::interval_at(now, HANDSHAKE_INTERVAL);
        let mut ping = tokio::time::interval_at(now + PING_INTERVAL, PING_INTERVAL);
        let mut tracking = tokio::time::interval_at(now, tracking_interval);

        handshake.set_missed_tick_behavior(MissedTickBehavior::Delay);
        ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
        tracking.set_missed_tick_behavior(MissedTickBehavior::Delay);

        Self {
            handshake,
            ping,
            tracking,
            last_received: now,
        }
    }

    pub fn received(&mut self) {
        self.last_received = Instant::now();
    }

    pub async fn due(&mut self) -> Result<Due> {
        let silence = self.last_received + SILENCE_TIMEOUT;

        tokio::select! { biased;
            () = tokio::time::sleep_until(silence) => Err(Error::Network("viewer socket silent".into())),
            _ = self.handshake.tick() => Ok(Due::Handshake),
            _ = self.ping.tick() => Ok(Due::Ping),
            _ = self.tracking.tick() => Ok(Due::Tracking),
        }
    }
}

pub fn next_backoff(failures: u32) -> Duration {
    let secs = BACKOFF_MIN_SECS.saturating_mul(1u64 << failures.min(5));

    Duration::from_secs(secs.min(BACKOFF_MAX_SECS))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewerEvent {
    // ! The watch time Kick credits for one tracking frame: the time since
    // the previous frame of the same connection, none for its first.
    TrackingSent(Duration),
    // ! The live to watch could not be read, on the site's own data address: the socket's host
    // was not even asked.
    Unread(Error),
    // ! That address answers, without a live to watch.
    NoLive,
    // ! The session could not be opened, or dropped.
    Failed(Error),
    // ! The session could not be opened: the machine's resolver answers
    // this address for the socket's host, a DNS or ad blocker's.
    Blocked(IpAddr),
}

// ! DNS blockers answer with `0.0.0.0`, `::` or a loopback: when every
// address found is one, the name is blocked, not just down.
pub fn blocking_address(addresses: &[IpAddr]) -> Option<IpAddr> {
    let first = *addresses.first()?;

    addresses
        .iter()
        .all(|ip| ip.is_unspecified() || ip.is_loopback())
        .then_some(first)
}

// ! Only a direct connection asks the machine's own resolver: through a
// proxy, the proxy resolves the name.
async fn dns_blocked(client: &KickClient, error: &Error) -> Option<IpAddr> {
    if client.http.proxied() || !matches!(error, Error::Transport(_) | Error::Network(_)) {
        return None;
    }

    let found = tokio::net::lookup_host((WatchSocketHost::Websockets.name(), 443))
        .await
        .ok()?;

    blocking_address(&found.map(|address| address.ip()).collect::<Vec<_>>())
}

async fn send_text(socket: &mut Socket, text: impl Into<String>) -> Result<()> {
    socket
        .send(Message::Text(text.into()))
        .await
        .map_err(|error| socket_error("viewer socket send", error))
}

async fn hold(
    socket: &mut Socket,
    channel_id: u64,
    livestream_id: u64,
    vod_id: &str,
    cadence: &mut WatchCadence,
    cancel: &CancellationToken,
    events: &mpsc::Sender<ViewerEvent>,
) -> Option<Error> {
    let mut last_tracking: Option<Instant> = None;

    loop {
        tokio::select! { biased;
            () = cancel.cancelled() => return None,
            due = cadence.due() => {
                match due {
                    Err(error) => return Some(error),
                    Ok(Due::Handshake) => {
                        if let Err(error) = send_text(socket, handshake_message(channel_id)).await {
                            return Some(error);
                        }
                    }
                    Ok(Due::Ping) => {
                        if let Err(error) = send_text(socket, ping_message()).await {
                            return Some(error);
                        }
                    }
                    Ok(Due::Tracking) => {
                        if let Err(error) = send_text(socket, tracking_message(channel_id, livestream_id, vod_id)).await {
                            return Some(error);
                        }

                        let now = Instant::now();

                        if let Some(previous) = last_tracking.replace(now) {
                            let _ = events.send(ViewerEvent::TrackingSent(now - previous)).await;
                        }
                    }
                }
            }
            frame = socket.next() => {
                match frame {
                    None => return Some(Error::Network("viewer socket closed".into())),
                    Some(Err(error)) => return Some(socket_error("viewer socket read", error)),
                    Some(Ok(Message::Text(text))) => {
                        cadence.received();

                        match parse_incoming(&text) {
                            IncomingMessage::Heartbeat => {
                                if let Err(error) = send_text(socket, heartbeat_echo()).await {
                                    return Some(error);
                                }
                            }
                            IncomingMessage::Error(message) => {
                                tracing::debug!(%message, "viewer socket error frame");
                            }
                            IncomingMessage::Pong | IncomingMessage::HandshakeAck | IncomingMessage::Other => {}
                        }
                    }
                    Some(Ok(_)) => cadence.received(),
                }
            }
        }
    }
}

// ! The failures count back from zero once a connection held for a while:
// only a session that opened counts, never a slow failed opening.
async fn backoff(
    cancel: &CancellationToken,
    failures: &mut u32,
    connected_at: Option<Instant>,
) -> bool {
    if connected_at.is_some_and(|at| at.elapsed() > STEADY_AFTER) {
        *failures = 0;
    }

    let delay = spread_retry(next_backoff(*failures));

    *failures = failures.saturating_add(1);

    tokio::select! { biased;
        () = cancel.cancelled() => false,
        () = tokio::time::sleep(delay) => true,
    }
}

// ! One session watches one channel; the engine decides how many sessions
// to run per account (Kick credits one stream at a time, so usually one,
// but the socket itself has no such limit).
pub async fn run(
    client: KickClient,
    channel_id: u64,
    slug: String,
    livestream_id: u64,
    settings: &WatchIntervalCache,
    cancel: CancellationToken,
    events: mpsc::Sender<ViewerEvent>,
) {
    let mut failures: u32 = 0;

    loop {
        let opened = tokio::select! { biased;
            () = cancel.cancelled() => return,
            opened = async {
                let vod_id = fetch_vod_id(&client, &slug)
                    .await
                    .map_err(ViewerEvent::Unread)?
                    .ok_or(ViewerEvent::NoLive)?;
                let socket = open_socket(&client, channel_id)
                    .await
                    .map_err(ViewerEvent::Failed)?;

                Ok((socket, vod_id))
            } => opened,
        };

        let (mut socket, vod_id) = match opened {
            Ok(opened) => opened,
            Err(mut event) => {
                if let ViewerEvent::Failed(error) = &event {
                    if let Some(address) = dns_blocked(&client, error).await {
                        event = ViewerEvent::Blocked(address);
                    }
                }

                let _ = events.send(event).await;

                if !backoff(&cancel, &mut failures, None).await {
                    return;
                }

                continue;
            }
        };

        let connected_at = Instant::now();

        let tracking_interval = settings.get(&client.http).await;
        let mut cadence = WatchCadence::new(Instant::now(), tracking_interval);
        let ended = hold(
            &mut socket,
            channel_id,
            livestream_id,
            &vod_id,
            &mut cadence,
            &cancel,
            &events,
        )
        .await;

        let Some(error) = ended else {
            return;
        };

        let _ = events.send(ViewerEvent::Failed(error)).await;

        if !backoff(&cancel, &mut failures, Some(connected_at)).await {
            return;
        }
    }
}
