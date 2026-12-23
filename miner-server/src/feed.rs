use std::sync::Arc;
use std::time::Duration;

use miner_core::api::{Snapshot, SNAPSHOT_PUSH_DEBOUNCE_MS};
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
    type Snapshot = Snapshot;

    fn changed(&self) -> &Notify {
        &self.0.changed
    }

    async fn build(&self) -> Option<Snapshot> {
        let mut snapshot = match self.0.visible_snapshot().await {
            Ok(snapshot) => snapshot,
            Err(error) => {
                tracing::warn!(%error, "snapshot not built, the clients keep the last one");

                return None;
            }
        };
        snapshot.build = crate::routes::ui_build();

        Some(snapshot)
    }
}
