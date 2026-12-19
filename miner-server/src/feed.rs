use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::Utf8Bytes;
use miner_core::api::{ServerMessage, SNAPSHOT_PUSH_DEBOUNCE_MS};
use miner_core::Manager;
use miner_kit::server::feed::SnapshotSource;
use tokio::sync::Notify;

pub type SnapshotFeed = miner_kit::server::feed::SnapshotFeed<Snapshots>;

pub struct Snapshots(Arc<Manager>);

pub fn snapshot_feed(manager: Arc<Manager>) -> Arc<SnapshotFeed> {
    SnapshotFeed::new(
        Snapshots(manager),
        Duration::from_millis(SNAPSHOT_PUSH_DEBOUNCE_MS),
    )
}

impl SnapshotSource for Snapshots {
    type Message = Utf8Bytes;

    fn changed(&self) -> &Notify {
        &self.0.changed
    }

    async fn build(&self) -> Option<Utf8Bytes> {
        let mut snapshot = match self.0.visible_snapshot().await {
            Ok(snapshot) => snapshot,
            Err(error) => {
                tracing::warn!(%error, "snapshot not built, the clients keep the last one");

                return None;
            }
        };
        snapshot.build = crate::routes::ui_build();

        let message = ServerMessage::Snapshot {
            snapshot: Box::new(snapshot),
        };

        match serde_json::to_string(&message) {
            Ok(text) => Some(text.into()),
            Err(error) => {
                tracing::warn!(%error, "snapshot not serialised");

                None
            }
        }
    }
}
