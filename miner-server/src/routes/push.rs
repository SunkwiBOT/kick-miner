use super::*;

use miner_core::events::MinerEvent;
use miner_core::notifications::{self, DaySummary};
use miner_kit::notifications::{BrowserNotice, Recent};
use miner_kit::server::push::{self, PushSource, Pushed};
use tokio::sync::broadcast::{self, error::RecvError};

// ! Only for a page of this same dashboard: a websocket skips the browser's
// CORS checks, so another site could otherwise read the snapshot (webhook
// URLs, proxies) through it.
pub(super) async fn events(
    State(state): State<Shared>,
    Extension(lease): Extension<SessionLease>,
    headers: HeaderMap,
    gate::Socket(upgrade): gate::Socket,
) -> Response {
    if !state.access.allows_origin(&headers) {
        return Failure::from(ErrorCode::Unauthorized).into_response();
    }

    let source = LiveMessages {
        manager: state.manager.clone(),
        events: state.manager.subscribe(),
        summaries: state.manager.subscribe_summaries(),
        held: None,
        notice: None,
        told: notifications::told_lately(),
    };

    push::limit(upgrade)
        .on_upgrade(move |socket| push::stream(state.snapshots.clone(), socket, lease, source))
}

struct LiveMessages {
    manager: Arc<Manager>,
    events: broadcast::Receiver<MinerEvent>,
    summaries: broadcast::Receiver<Arc<DaySummary>>,
    // ! An event received but not pushed yet: kept across a cancelled call.
    held: Option<MinerEvent>,
    // ! The browser notification of the event just pushed, pushed next.
    notice: Option<BrowserNotice>,
    told: Recent,
}

impl LiveMessages {
    // ! The event, and its browser notification kept for the next call when « Browser
    // notifications » wants it.
    async fn event(&mut self, event: MinerEvent) -> Pushed<ServerMessage> {
        self.held = Some(event);

        let settings = self.manager.global_settings().await;
        let Some(event) = self.held.take() else {
            return Pushed::Skipped;
        };

        if notifications::browser_wanted(&settings.notifications, &event)
            && notifications::told_once(&mut self.told, &event)
        {
            self.notice = Some(notifications::browser_notice(event.clone(), &settings));
        }

        Pushed::Message(ServerMessage::Event {
            event: Box::new(event),
        })
    }
}

impl PushSource for LiveMessages {
    type Message = ServerMessage;

    // ! While the app password locks the vault, nothing of an account goes
    // out but the reduced snapshot: what was held for later is dropped too.
    async fn next(&mut self) -> Pushed<ServerMessage> {
        let pushed = if let Some(notice) = self.notice.take() {
            Pushed::Message(ServerMessage::Notice { notice })
        } else if let Some(event) = self.held.take() {
            self.event(event).await
        } else {
            let received = tokio::select! {
                event = self.events.recv() => event,
                Ok(summary) = self.summaries.recv() => {
                    // ! Pushed by the next call, as an event's own.
                    if summary.browser {
                        self.notice = Some(summary.browser_notice());
                    }

                    return Pushed::Skipped;
                }
            };

            match received {
                Ok(event) => self.event(event).await,
                Err(RecvError::Lagged(_)) => Pushed::Stale,
                Err(RecvError::Closed) => Pushed::Closed,
            }
        };

        match pushed {
            Pushed::Message(_) if !self.manager.vault_status().await.unlocked => {
                self.notice = None;
                self.held = None;

                Pushed::Skipped
            }
            pushed => pushed,
        }
    }
}
