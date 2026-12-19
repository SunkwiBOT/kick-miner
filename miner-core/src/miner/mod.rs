pub mod account;
mod kick_api;
pub mod manager;

use tokio::sync::broadcast;

use crate::events::{EventKind, MinerEvent};
use crate::store::Store;

pub(crate) fn record_event(
    store: &Store,
    events: &broadcast::Sender<MinerEvent>,
    mut event: MinerEvent,
) {
    match store.push_history(&event) {
        Ok(id) => event.id = id,
        Err(error) => tracing::warn!(%error, "history write failed"),
    }

    announce(events, event);
}

fn announce(events: &broadcast::Sender<MinerEvent>, event: MinerEvent) {
    let account = Some(event.account_login.as_str()).filter(|login| !login.is_empty());

    match event.kind {
        EventKind::Error | EventKind::DropUnlinked => tracing::warn!(account, "{}", event.title),
        _ => tracing::info!(account, "{}", event.title),
    }

    let _ = events.send(event);
}
