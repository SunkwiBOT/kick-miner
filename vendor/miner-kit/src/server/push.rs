// ! The dashboard's push channel over a websocket: the shared snapshot feed
// first and on every change, then the app's own live messages, with pings, a
// send timeout and the session's end. The app hands its messages through
// `PushSource` and keeps the route (its origin check and refusal).

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{close_code, CloseFrame, Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use serde::Serialize;

use super::feed::{SnapshotFeed, SnapshotSource};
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

// ! The client only answers pings and closes: anything bigger is refused.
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

async fn send_snapshot(socket: &mut WebSocket, text: Option<Utf8Bytes>) -> bool {
    match text {
        Some(text) => send_message(socket, Message::Text(text)).await,
        None => true,
    }
}

pub async fn stream<S, P>(
    snapshots: Arc<SnapshotFeed<S>>,
    mut socket: WebSocket,
    lease: SessionLease,
    mut source: P,
) where
    S: SnapshotSource<Message = Utf8Bytes>,
    P: PushSource,
{
    let mut published = snapshots.subscribe();

    snapshots.publish().await;

    let first = published.borrow_and_update().clone();

    if !send_snapshot(&mut socket, first).await {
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

                if !send_snapshot(&mut socket, text).await {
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
                Some(Ok(_)) => answered = true,
            }
        }
    }
}
