// ! Delivers the app's live events to its local API webhooks: one worker per
// webhook, so deliveries to one stay in order and a receiver retrying with
// backoff holds back neither another webhook nor the events behind it.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::webhooks::{
    Delivery, RetryPolicy, WebhookError, WebhookSecret, WebhookSender, WebhookTarget,
};
use crate::sync::locked;

// ! One per webhook, newest last: enough to see a recent run of failures
// without growing without bound. Kept for the running session only, not
// persisted (a restart starts a fresh log, like the request log's ring).
const DELIVERY_LOG_CAPACITY: usize = 20;
pub const TEST_EVENT: &str = "TEST";
// ! Events waiting for one webhook while it retries an earlier one: past
// this, a receiver down for minutes loses new events instead of growing the
// queue without bound.
pub const WEBHOOK_QUEUE_CAPACITY: usize = 64;
const QUEUE_FULL: &str = "the webhook's queue is full: this event was dropped";

// ! Sent by the app whenever a webhook's delivery parts may have changed: its
// worker stops, retries included, and the next event starts a new one with
// what the store holds then. Nothing is ever delivered with a stale target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookChange {
    // ! Edited, disabled or given a new secret.
    One(String),
    // ! Deleted: its delivery log goes with it.
    Removed(String),
    // ! The vault locked: no secret can be read until it opens again.
    All,
}

pub struct WebhookParts {
    pub id: String,
    pub target: WebhookTarget,
    pub secret: WebhookSecret,
}

// ! What the dispatcher needs from the app: its event stream, its webhook
// changes and each webhook's validated target and unsealed secret.
pub trait WebhookSource: Send + Sync + 'static {
    type Event: Serialize + Clone + Send + Sync + 'static;

    fn event_kind(event: &Self::Event) -> &str;
    fn subscribe_events(&self) -> broadcast::Receiver<Self::Event>;
    fn subscribe_webhook_changes(&self) -> broadcast::Receiver<WebhookChange>;
    // ! Every enabled webhook subscribed to `kind`; none while the vault is locked.
    fn webhook_targets_for(&self, kind: &str) -> Vec<WebhookParts>;
    // ! The one webhook, if enabled, whatever its event filter.
    fn webhook_target_by_id(&self, id: &str) -> Option<WebhookParts>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum WebhookDeliveryOutcome {
    Delivered,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "WebhookDeliveryType"))]
pub struct WebhookDelivery {
    pub at: Timestamp,
    pub event: String,
    pub outcome: WebhookDeliveryOutcome,
    pub attempts: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub detail: Option<String>,
}

#[derive(Default)]
pub struct DeliveryLog {
    by_webhook: Mutex<HashMap<String, VecDeque<WebhookDelivery>>>,
}

impl DeliveryLog {
    fn record(&self, webhook_id: &str, delivery: WebhookDelivery) {
        let mut by_webhook = locked(&self.by_webhook);
        let log = by_webhook.entry(webhook_id.to_owned()).or_default();

        if log.len() >= DELIVERY_LOG_CAPACITY {
            log.pop_front();
        }

        log.push_back(delivery);
    }

    fn forget(&self, webhook_id: &str) {
        locked(&self.by_webhook).remove(webhook_id);
    }

    // ! Newest first.
    pub fn deliveries(&self, webhook_id: &str) -> Vec<WebhookDelivery> {
        locked(&self.by_webhook)
            .get(webhook_id)
            .map(|log| log.iter().rev().cloned().collect())
            .unwrap_or_default()
    }
}

pub struct WebhookDispatcher<S: WebhookSource> {
    source: Arc<S>,
    sender: WebhookSender,
    test_sender: WebhookSender,
    test_message: String,
    pub log: DeliveryLog,
    workers: Mutex<HashMap<String, Worker<S::Event>>>,
}

struct Worker<E> {
    events: mpsc::Sender<Arc<E>>,
    cancel: CancellationToken,
}

impl<S: WebhookSource> WebhookDispatcher<S> {
    // ! `test_message` is the body of the "send a test event" delivery.
    pub fn new(
        source: Arc<S>,
        user_agent: &str,
        retry: RetryPolicy,
        test_message: String,
    ) -> Result<Arc<Self>, WebhookError> {
        Ok(Arc::new(Self {
            source,
            sender: WebhookSender::new(user_agent, retry)?,
            // ! The test button answers within the HTTP request that asked:
            // one attempt, no backoff.
            test_sender: WebhookSender::new(
                user_agent,
                RetryPolicy {
                    attempts: 1,
                    ..retry
                },
            )?,
            test_message,
            log: DeliveryLog::default(),
            workers: Mutex::default(),
        }))
    }

    // ! Subscribed here, before the task runs: an event the app sends right
    // after this call (the version change at its start) is never missed.
    pub fn start(self: &Arc<Self>) {
        let events = self.source.subscribe_events();
        let changes = self.source.subscribe_webhook_changes();
        let this = self.clone();

        tokio::spawn(async move { this.run(events, changes).await });
    }

    async fn run(
        self: Arc<Self>,
        mut events: broadcast::Receiver<S::Event>,
        mut changes: broadcast::Receiver<WebhookChange>,
    ) {
        loop {
            tokio::select! {
                // ! A change seen first never lets a later event go out with
                // the webhook's old target or secret.
                biased;

                change = changes.recv() => match change {
                    Ok(WebhookChange::One(id)) => self.retire(Some(&id)),
                    Ok(WebhookChange::Removed(id)) => {
                        self.retire(Some(&id));
                        self.log.forget(&id);
                    }
                    Ok(WebhookChange::All) | Err(RecvError::Lagged(_)) => self.retire(None),
                    Err(RecvError::Closed) => return,
                },
                event = events.recv() => match event {
                    Ok(event) => self.dispatch(Arc::new(event)),
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                },
            }
        }
    }

    fn dispatch(self: &Arc<Self>, event: Arc<S::Event>) {
        let kind = S::event_kind(&event);
        let targets = self.source.webhook_targets_for(kind);
        let mut workers = locked(&self.workers);

        for parts in targets {
            let id = parts.id.clone();
            let worker = workers
                .entry(id.clone())
                .or_insert_with(|| self.spawn_worker(parts));

            if worker.events.try_send(event.clone()).is_err() {
                self.log.record(
                    &id,
                    WebhookDelivery {
                        at: Timestamp::now(),
                        event: kind.to_owned(),
                        outcome: WebhookDeliveryOutcome::Failed,
                        attempts: 0,
                        detail: Some(QUEUE_FULL.to_owned()),
                    },
                );
            }
        }
    }

    fn spawn_worker(self: &Arc<Self>, parts: WebhookParts) -> Worker<S::Event> {
        let (events, queue) = mpsc::channel(WEBHOOK_QUEUE_CAPACITY);
        let cancel = CancellationToken::new();
        let this = self.clone();
        let stop = cancel.clone();

        tokio::spawn(async move { this.work(&parts, queue, &stop).await });

        Worker { events, cancel }
    }

    async fn work(
        &self,
        parts: &WebhookParts,
        mut queue: mpsc::Receiver<Arc<S::Event>>,
        cancel: &CancellationToken,
    ) {
        loop {
            let event = tokio::select! {
                biased;

                () = cancel.cancelled() => break,
                event = queue.recv() => match event {
                    Some(event) => event,
                    None => return,
                },
            };
            let kind = S::event_kind(&event);
            let result = self
                .sender
                .deliver(&parts.target, &parts.secret, kind, &*event, cancel)
                .await;

            self.log.record(&parts.id, delivery_of(kind, result));
        }

        queue.close();

        while let Ok(event) = queue.try_recv() {
            self.log.record(
                &parts.id,
                delivery_of(S::event_kind(&event), Err(WebhookError::Cancelled)),
            );
        }
    }

    // ! A webhook changed (`Some`), or the vault locked (`None`): its retries
    // stop and what it still queued is dropped; its next event starts a
    // worker with what the store holds then.
    fn retire(&self, id: Option<&str>) {
        let retired: Vec<Worker<S::Event>> = {
            let mut workers = locked(&self.workers);

            match id {
                Some(id) => workers.remove(id).into_iter().collect(),
                None => workers.drain().map(|(_, worker)| worker).collect(),
            }
        };

        for worker in retired {
            worker.cancel.cancel();
        }
    }

    // ! A one-off delivery outside the event stream, for the "send a test
    // event" button: the same envelope as a real delivery, with an event type
    // no real event uses.
    pub async fn test(&self, webhook_id: &str) -> Option<WebhookDelivery> {
        let parts = self.source.webhook_target_by_id(webhook_id)?;
        let result = self
            .test_sender
            .deliver(
                &parts.target,
                &parts.secret,
                TEST_EVENT,
                &serde_json::json!({ "message": self.test_message }),
                &CancellationToken::new(),
            )
            .await;
        let delivery = delivery_of(TEST_EVENT, result);

        self.log.record(webhook_id, delivery.clone());

        Some(delivery)
    }
}

fn delivery_of(event: &str, result: Result<Delivery, WebhookError>) -> WebhookDelivery {
    let (outcome, attempts, detail) = match result {
        Ok(delivery) => (WebhookDeliveryOutcome::Delivered, delivery.attempts, None),
        Err(WebhookError::Cancelled) => (WebhookDeliveryOutcome::Cancelled, 0, None),
        Err(error @ WebhookError::Exhausted { attempts, .. }) => (
            WebhookDeliveryOutcome::Failed,
            attempts,
            Some(error.to_string()),
        ),
        Err(error) => (WebhookDeliveryOutcome::Failed, 1, Some(error.to_string())),
    };

    WebhookDelivery {
        at: Timestamp::now(),
        event: event.to_owned(),
        outcome,
        attempts,
        detail,
    }
}
