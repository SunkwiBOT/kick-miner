// ! The dashboard's live snapshot, built at most once per debounce interval
// and only while someone listens: every push channel shares the same
// serialised messages instead of building its own.

use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::extract::ws::Utf8Bytes;
use serde::Serialize;
use tokio::sync::{watch, Mutex, Notify};

use crate::snapshot_patch::NumberedSnapshot;

pub trait SnapshotSource: Send + Sync + 'static {
    type Snapshot: Serialize + Send;

    // ! Fires whenever anything the snapshot shows may have changed.
    fn changed(&self) -> &Notify;
    // ! `None` keeps the clients on the last snapshot (the reason is logged by the app).
    fn build(&self) -> impl Future<Output = Option<Self::Snapshot>> + Send;
}

pub struct Published {
    snapshot: NumberedSnapshot,
    // ! The message of what changed since the snapshot published before, for the pages that got
    // that one.
    patch: Option<(u64, Utf8Bytes)>,
    // ! The message of the whole snapshot, written once for every page that needs it.
    whole: OnceLock<Utf8Bytes>,
}

impl Published {
    pub fn number(&self) -> u64 {
        self.snapshot.number()
    }

    // ! The message for a page that last got the snapshot numbered `sent`.
    pub fn page_message(&self, sent: Option<u64>) -> Utf8Bytes {
        match &self.patch {
            Some((from, patch)) if Some(*from) == sent => patch.clone(),
            _ => self
                .whole
                .get_or_init(|| {
                    format!(
                        "{{\"type\":\"SNAPSHOT\",\"number\":{},\"snapshot\":{}}}",
                        self.number(),
                        self.snapshot.text()
                    )
                    .into()
                })
                .clone(),
        }
    }

    // ! The whole snapshot without its number, as the local API's stream gives it.
    pub fn plain_message(&self) -> String {
        format!(
            "{{\"type\":\"SNAPSHOT\",\"snapshot\":{}}}",
            self.snapshot.text()
        )
    }
}

pub type Latest = Option<Arc<Published>>;

// ! A dashboard page that understands patches listens: they are worked out while at least one does.
pub struct PageLease(Arc<AtomicUsize>);

impl Drop for PageLease {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct SnapshotFeed<S: SnapshotSource> {
    source: S,
    debounce: Duration,
    latest: watch::Sender<Latest>,
    pages: Arc<AtomicUsize>,
    stale: AtomicBool,
    building: Mutex<()>,
}

impl<S: SnapshotSource> SnapshotFeed<S> {
    pub fn new(source: S, debounce: Duration) -> Arc<Self> {
        Arc::new(Self {
            source,
            debounce,
            latest: watch::Sender::new(None),
            pages: Arc::default(),
            stale: AtomicBool::new(true),
            building: Mutex::new(()),
        })
    }

    pub fn start(self: &Arc<Self>) {
        let this = self.clone();

        tokio::spawn(async move { this.run().await });
    }

    async fn run(self: Arc<Self>) {
        let mut debounce = tokio::time::interval(self.debounce);

        // ! One waiter stays armed between iterations, so a change signalled
        // while the loop builds is not lost.
        let changed = self.source.changed().notified();
        tokio::pin!(changed);
        changed.as_mut().enable();

        loop {
            tokio::select! {
                _ = &mut changed => {
                    self.mark_stale();
                    changed.set(self.source.changed().notified());
                    changed.as_mut().enable();
                }
                _ = debounce.tick() => {
                    if self.latest.receiver_count() > 0 {
                        self.publish().await;
                    }
                }
            }
        }
    }

    pub fn subscribe(&self) -> watch::Receiver<Latest> {
        self.latest.subscribe()
    }

    pub fn page(&self) -> PageLease {
        self.pages.fetch_add(1, Ordering::SeqCst);

        PageLease(self.pages.clone())
    }

    pub fn mark_stale(&self) {
        self.stale.store(true, Ordering::SeqCst);
    }

    pub async fn publish(&self) {
        let _one_at_a_time = self.building.lock().await;

        if !self.stale.swap(false, Ordering::SeqCst) {
            return;
        }

        let Some(snapshot) = self.source.build().await else {
            return;
        };
        let previous = self.latest.borrow().clone();
        let number = previous.as_ref().map_or(1, |known| known.number() + 1);

        match NumberedSnapshot::new(number, &snapshot) {
            Ok(snapshot) => {
                let patch = previous
                    .filter(|_| self.pages.load(Ordering::SeqCst) > 0)
                    .and_then(|known| {
                        let from = known.number();
                        let patch = snapshot.patch_from(&known.snapshot)?;
                        let message = format!(
                            "{{\"type\":\"SNAPSHOT_PATCH\",\"from\":{from},\"number\":{number},\"patch\":{patch}}}"
                        );

                        Some((from, message.into()))
                    });

                self.latest.send_replace(Some(Arc::new(Published {
                    snapshot,
                    patch,
                    whole: OnceLock::new(),
                })));
            }
            Err(error) => tracing::warn!(%error, "snapshot not serialised"),
        }
    }
}
