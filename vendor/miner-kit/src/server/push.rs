// ! The dashboard's push channel over a websocket: the shared snapshot feed
// first and on every change, then the app's own live messages, with pings, a
// send timeout and the session's end. The app hands its messages through
// `PushSource` and keeps the route (its origin check and refusal).

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{close_code, CloseFrame, Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use serde::Serialize;

use super::feed::{Published, SnapshotFeed, SnapshotSource};
use super::sessions::{SessionLease, SocketClose};

// ! A client that stops reading would otherwise hold its push channel, and
// the end of its session, open.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
// ! A proxy closes a silent websocket (nginx after 60 s), and a connection
// that died halfway would otherwise stay open: a ping left unanswered ends it.
const PING_INTERVAL: Duration = Duration::from_secs(30);
const INCOMING_MESSAGE_MAX_BYTES: usize = 4 * 1024;

pub enum Pushed<M> {
    Message(M),
    // ! The app's stream fell behind: the next snapshot is rebuilt so the
    // page catches up on what it missed.
    Stale,
    // ! Missed messages the page needs no catching up on.
    Skipped,
    Closed,
}

pub trait PushSource: Send + 'static {
    type Message: Serialize + Send;

    // ! Cancel-safe: the channel drops it whenever another branch fires first.
    fn next(&mut self) -> impl Future<Output = Pushed<Self::Message>> + Send;
}

// ! The client only answers pings, closes and asks for a snapshot: anything bigger is refused.
pub fn limit(upgrade: WebSocketUpgrade) -> WebSocketUpgrade {
    upgrade
        .max_message_size(INCOMING_MESSAGE_MAX_BYTES)
        .max_frame_size(INCOMING_MESSAGE_MAX_BYTES)
}

async fn send_message(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        tokio::time::timeout(SEND_TIMEOUT, socket.send(message)).await,
        Ok(Ok(()))
    )
}

// ! A page that misses the snapshot a patch applies to asks for the whole one with this text.
const SNAPSHOT_ASKED: &str = "SNAPSHOT";
// ! A page that understands patches says so with this text. One left open from an older version
// never does, and keeps getting whole snapshots.
const PATCHES_UNDERSTOOD: &str = "SNAPSHOT_PATCH";

// ! The whole snapshot first, then for a page that `patches`, what changed since the one it got last.
async fn send_snapshot(
    socket: &mut WebSocket,
    sent: &mut Option<u64>,
    patches: bool,
    published: Option<Arc<Published>>,
) -> bool {
    let Some(published) = published else {
        return true;
    };
    let text = published.page_message(sent.filter(|_| patches));

    *sent = Some(published.number());

    send_message(socket, Message::Text(text)).await
}

pub async fn stream<S, P>(
    snapshots: Arc<SnapshotFeed<S>>,
    mut socket: WebSocket,
    lease: SessionLease,
    mut source: P,
) where
    S: SnapshotSource,
    P: PushSource,
{
    let mut page = None;
    let mut published = snapshots.subscribe();

    snapshots.publish().await;

    let first = published.borrow_and_update().clone();

    let mut sent = None;

    if !send_snapshot(&mut socket, &mut sent, false, first).await {
        return;
    }

    let session_ended = lease.ended();
    tokio::pin!(session_ended);

    let mut ping =
        tokio::time::interval_at(tokio::time::Instant::now() + PING_INTERVAL, PING_INTERVAL);
    let mut answered = true;

    ping.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    // ! Biased: once the session ends, not one more message goes out.
    loop {
        tokio::select! {
            biased;

            _ = &mut session_ended => {
                // ! A header lease ends on its own short deadline, by design:
                // a normal close (not `SessionEnded`) lets the UI's own retry
                // reconnect it through the proxy, which re-admits the header,
                // instead of showing a sign-in screen for nothing.
                let close = if lease.renewable() {
                    CloseFrame {
                        code: close_code::NORMAL,
                        reason: Utf8Bytes::default(),
                    }
                } else {
                    CloseFrame {
                        code: SocketClose::SessionEnded.code(),
                        reason: SocketClose::SessionEnded.reason().into(),
                    }
                };
                send_message(&mut socket, Message::Close(Some(close))).await;

                return;
            }
            changed = published.changed() => {
                if changed.is_err() {
                    return;
                }

                let text = published.borrow_and_update().clone();

                if !send_snapshot(&mut socket, &mut sent, page.is_some(), text).await {
                    return;
                }
            }
            pushed = source.next() => match pushed {
                Pushed::Message(message) => {
                    let Ok(text) = serde_json::to_string(&message) else {
                        return;
                    };

                    if !send_message(&mut socket, Message::Text(text.into())).await {
                        return;
                    }
                }
                Pushed::Stale => snapshots.mark_stale(),
                Pushed::Skipped => {}
                Pushed::Closed => return,
            },
            _ = ping.tick() => {
                if !answered || !send_message(&mut socket, Message::Ping(Default::default())).await {
                    return;
                }

                answered = false;
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return,
                Some(Ok(Message::Text(text))) if text.as_str() == SNAPSHOT_ASKED => {
                    answered = true;
                    sent = None;

                    let latest = published.borrow_and_update().clone();

                    if !send_snapshot(&mut socket, &mut sent, page.is_some(), latest).await {
                        return;
                    }
                }
                Some(Ok(Message::Text(text))) if text.as_str() == PATCHES_UNDERSTOOD => {
                    answered = true;
                    page.get_or_insert_with(|| snapshots.page());
                }
                Some(Ok(_)) => answered = true,
            }
        }
    }
}
