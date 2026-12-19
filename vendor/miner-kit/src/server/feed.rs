// ! The dashboard's live snapshot, built at most once per debounce interval
// and only while someone listens: every push channel shares the same
// serialised message instead of building its own.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{watch, Mutex, Notify};

pub trait SnapshotSource: Send + Sync + 'static {
    type Message: Clone + Send + Sync + 'static;

    // ! Fires whenever anything the snapshot shows may have changed.
    fn changed(&self) -> &Notify;
    // ! `None` keeps the clients on the last message (the reason is logged by the app).
    fn build(&self) -> impl Future<Output = Option<Self::Message>> + Send;
}

pub struct SnapshotFeed<S: SnapshotSource> {
    source: S,
    debounce: Duration,
    latest: watch::Sender<Option<S::Message>>,
    stale: AtomicBool,
    building: Mutex<()>,
}

impl<S: SnapshotSource> SnapshotFeed<S> {
    pub fn new(source: S, debounce: Duration) -> Arc<Self> {
        Arc::new(Self {
            source,
            debounce,
            latest: watch::Sender::new(None),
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

    pub fn subscribe(&self) -> watch::Receiver<Option<S::Message>> {
        self.latest.subscribe()
    }

    pub fn mark_stale(&self) {
        self.stale.store(true, Ordering::SeqCst);
    }

    pub async fn publish(&self) {
        let _one_at_a_time = self.building.lock().await;

        if !self.stale.swap(false, Ordering::SeqCst) {
            return;
        }

        if let Some(message) = self.source.build().await {
            self.latest.send_replace(Some(message));
        }
    }
}
