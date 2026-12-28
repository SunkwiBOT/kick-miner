pub mod account;
mod kick_api;
pub mod manager;

use tokio::sync::broadcast;

use crate::events::{EventKind, MinerEvent};
use crate::store::{chosen_avatar, Store};

pub(crate) fn record_event(
    store: &Store,
    events: &broadcast::Sender<MinerEvent>,
    mut event: MinerEvent,
) {
    match store.push_history(&event) {
        Ok(id) => event.id = id,
        Err(error) => tracing::warn!(%error, "history write failed"),
    }

    announce(store, events, event);
}

fn announce(store: &Store, events: &broadcast::Sender<MinerEvent>, mut event: MinerEvent) {
    if !event.account_id.is_empty() {
        match store.account_looks(&event.account_id) {
            Ok((nickname, seed)) => {
                event.context.account_nickname = nickname;
                event.context.account_chosen_avatar = chosen_avatar(seed.as_deref());
            }
            Err(error) => tracing::warn!(%error, "the account's own name could not be read"),
        }
    }

    let account = Some(event.account_login.as_str()).filter(|login| !login.is_empty());

    match event.kind {
        EventKind::Error | EventKind::DropUnlinked => tracing::warn!(account, "{}", event.title),
        _ => tracing::info!(account, "{}", event.title),
    }

    let _ = events.send(event);
}
