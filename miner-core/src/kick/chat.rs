use std::collections::BTreeMap;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use reqwest::Method;
use reqwest_websocket::Message;
use serde_json::{json, Value};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use super::http::{socket_error, KickClient, Socket};
use super::WEB_ORIGIN;
use crate::error::{Error, Result};
use crate::requests::RequestKind;
use miner_kit::ids::random_uuid_v4;
use miner_kit::pace::spread_retry;

const REPLY_TIMEOUT: Duration = Duration::from_secs(15);
// ! The real client's own idle ceiling: a connection past it is as good as dropped.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(90);
const MENTIONS_QUEUE: usize = 32;
const MENTION_TEXT_MAX: usize = 300;
const BACKOFF_MIN_SECS: u64 = 5;
const BACKOFF_MAX_SECS: u64 = 120;
const STEADY_AFTER: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMention {
    pub channel: String,
    pub chatter: String,
    pub text: String,
}

pub struct Chat {
    // ! By chatroom id, read live-verified from a chat message's own `chatroom_id`: the slug a
    // mention reports is the one its streamer was given, not a re-lookup.
    desired: watch::Sender<BTreeMap<u64, String>>,
    mentions: mpsc::Receiver<ChatMention>,
    cancel: CancellationToken,
    task: Option<JoinHandle<()>>,
}

impl Chat {
    pub fn start(client: KickClient, cancel: CancellationToken) -> Self {
        let (desired, receiver) = watch::channel(BTreeMap::new());
        let (mentioned, mentions) = mpsc::channel(MENTIONS_QUEUE);
        let task = tokio::spawn(run(client, receiver, cancel.clone(), mentioned));

        Self {
            desired,
            mentions,
            cancel,
            task: Some(task),
        }
    }

    // ! Waits forever once the chat is closed, so it can sit in a `select!`.
    pub async fn next_mention(&mut self) -> ChatMention {
        match self.mentions.recv().await {
            Some(mention) => mention,
            None => std::future::pending().await,
        }
    }

    pub fn set_channels(&self, channels: BTreeMap<u64, String>) {
        self.desired.send_if_modified(|current| {
            if *current == channels {
                false
            } else {
                *current = channels;
                true
            }
        });
    }

    pub async fn close(&mut self) {
        self.cancel.cancel();

        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

fn next_backoff(failures: u32) -> Duration {
    let secs = BACKOFF_MIN_SECS.saturating_mul(1u64 << failures.min(5));

    Duration::from_secs(secs.min(BACKOFF_MAX_SECS))
}

async fn run(
    client: KickClient,
    mut desired: watch::Receiver<BTreeMap<u64, String>>,
    cancel: CancellationToken,
    mentioned: mpsc::Sender<ChatMention>,
) {
    let mut failures = 0u32;

    loop {
        if desired.borrow().is_empty() {
            tokio::select! { biased;
                _ = cancel.cancelled() => return,
                changed = desired.changed() => { if changed.is_err() { return; } }
            }

            continue;
        }

        let started = tokio::time::Instant::now();
        let result = tokio::select! { biased;
            _ = cancel.cancelled() => return,
            result = connection(&client, &mut desired, &mentioned) => result,
        };

        if let Err(error) = result {
            if started.elapsed() > STEADY_AFTER {
                failures = 0;
            }

            tracing::info!(account = %client.username, %error, "chat connection dropped; reconnecting");
        } else {
            failures = 0;
        }

        let delay = spread_retry(next_backoff(failures));

        failures = failures.saturating_add(1);

        tokio::select! { biased;
            _ = cancel.cancelled() => return,
            () = tokio::time::sleep(delay) => {}
        }
    }
}

async fn send_json(socket: &mut Socket, value: &Value) -> Result<()> {
    socket
        .send(Message::Text(value.to_string()))
        .await
        .map_err(|error| socket_error("chat send", error))
}

async fn fetch_connection_url(client: &KickClient, client_id: &str) -> Result<String> {
    let body = json!({
        "client": { "id": client_id, "type": "web" },
        "capabilities": { "accepted_providers": [{ "provider": "pusher" }, { "provider": "centrifugo" }] },
    });
    let response = client
        .http
        .send_with_headers(
            Method::POST,
            &format!("{WEB_ORIGIN}/api/v1/realtime/connection"),
            None,
            Some(&body),
            &[("x-app-platform", "web".to_string())],
            false,
            RequestKind::Api,
            client.account_id.as_deref(),
        )
        .await?;

    super::types::text(&response["data"]["connections"][0]["credentials"]["url"])
        .ok_or_else(|| Error::InvalidResponse("realtime connection url missing".into()))
}

async fn fetch_connect_token(client: &KickClient, client_id: &str) -> Result<String> {
    let body = json!({ "client_id": client_id });
    let response = client
        .http
        .send_with_headers(
            Method::POST,
            &format!("{WEB_ORIGIN}/api/v1/realtime/auth/connection"),
            None,
            Some(&body),
            &[("x-app-platform", "web".to_string())],
            false,
            RequestKind::Api,
            client.account_id.as_deref(),
        )
        .await?;

    super::types::text(&response["data"]["token"])
        .ok_or_else(|| Error::InvalidResponse("realtime auth token missing".into()))
}

async fn open_session(client: &KickClient) -> Result<Socket> {
    let client_id = random_uuid_v4();
    let url = fetch_connection_url(client, &client_id).await?;
    let token = fetch_connect_token(client, &client_id).await?;
    let mut socket = client
        .http
        .connect_socket(
            &url,
            client.account_id.as_deref(),
            RequestKind::Api,
            "chat socket",
        )
        .await?;

    send_json(
        &mut socket,
        &json!({ "connect": { "token": token, "name": "js" }, "id": 1 }),
    )
    .await?;

    loop {
        let message = tokio::time::timeout(REPLY_TIMEOUT, socket.next())
            .await
            .map_err(|_| Error::Network("chat connect timeout".into()))?
            .ok_or_else(|| Error::Network("chat closed".into()))?
            .map_err(|error| socket_error("chat read", error))?;
        let Message::Text(text) = message else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };

        if value["id"] == 1 {
            return if value.get("connect").is_some() {
                Ok(socket)
            } else {
                Err(Error::Network("chat refused the connection".into()))
            };
        }
    }
}

async fn connection(
    client: &KickClient,
    desired: &mut watch::Receiver<BTreeMap<u64, String>>,
    mentioned: &mpsc::Sender<ChatMention>,
) -> Result<()> {
    let wanted = desired.borrow_and_update().clone();

    if wanted.is_empty() {
        return Ok(());
    }

    let mut socket = open_session(client).await?;

    for (index, chatroom_id) in wanted.keys().enumerate() {
        send_json(
            &mut socket,
            &json!({
                "subscribe": { "channel": format!("chatrooms.{chatroom_id}.v2"), "flag": 1 },
                "id": index as u64 + 2,
            }),
        )
        .await?;
    }

    let mut last_received = tokio::time::Instant::now();

    loop {
        let silence = last_received + SILENCE_TIMEOUT;

        tokio::select! { biased;
            changed = desired.changed() => {
                changed.map_err(|_| Error::Network("chat closed".into()))?;

                // ! The channel set moved: reconnect and resubscribe to the new one, rather than
                // guess at Centrifugo's unsubscribe frame with nothing real to verify its shape.
                if *desired.borrow() != wanted {
                    return Ok(());
                }
            }
            () = tokio::time::sleep_until(silence) => {
                return Err(Error::Network("chat socket silent".into()));
            }
            message = socket.next() => {
                let message = message
                    .ok_or_else(|| Error::Network("chat closed".into()))?
                    .map_err(|error| socket_error("chat read", error))?;
                let Message::Text(text) = message else { continue };

                last_received = tokio::time::Instant::now();

                // ! The bare `{}` server heartbeat, live-verified: the real client echoes it back.
                if text == "{}" {
                    send_json(&mut socket, &json!({})).await?;
                    continue;
                }

                if let Some(mention) = parse_push(&text, &wanted, &client.username) {
                    let _ = mentioned.try_send(mention);
                }
            }
        }
    }
}

fn parse_push(text: &str, wanted: &BTreeMap<u64, String>, username: &str) -> Option<ChatMention> {
    let value: Value = serde_json::from_str(text).ok()?;
    let event_data = &value["push"]["pub"]["data"];

    if event_data["event"].as_str()? != "App\\Events\\ChatMessageEvent" {
        return None;
    }

    let inner: Value = serde_json::from_str(event_data["data"].as_str()?).ok()?;

    if inner["type"].as_str() != Some("message") {
        return None;
    }

    let channel = wanted.get(&inner["chatroom_id"].as_u64()?)?;
    let chatter = inner["sender"]["username"].as_str()?;
    let content = inner["content"].as_str()?;

    mention(username, channel, chatter, content)
}

fn mention(username: &str, channel: &str, chatter: &str, text: &str) -> Option<ChatMention> {
    if chatter.eq_ignore_ascii_case(username) {
        return None;
    }

    let bytes = text.as_bytes();
    let name = username.as_bytes();
    let named = text.match_indices('@').any(|(at, _)| {
        let rest = &bytes[at + 1..];

        rest.len() >= name.len()
            && rest[..name.len()].eq_ignore_ascii_case(name)
            && rest
                .get(name.len())
                .is_none_or(|next| !(next.is_ascii_alphanumeric() || *next == b'_'))
    });

    if !named {
        return None;
    }

    let text: String = text.chars().take(MENTION_TEXT_MAX).collect();

    Some(ChatMention {
        channel: channel.to_owned(),
        chatter: chatter.to_owned(),
        text,
    })
}
