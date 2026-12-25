// ! Several accounts can each notice the same channel going online or offline at nearly the same
// time: without this, every one of them sends its own notification. A notice carrying a
// `group_key` (set only for those events, by the app) is held for `MERGE_WINDOW` instead of being
// sent at once; any other notice that arrives with the same key in that window joins it, under
// one line naming every account it now speaks for. One arriving later still, within the app's
// `Brand::merge_horizon`, would only repeat it: it is dropped.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::task::AbortHandle;
use tokio::time::{Duration, Instant};

use super::{Layout, Line, Notice, NotificationTarget, Queues, Shared};
use crate::requests::RequestKind;
use crate::sync::locked;

const MERGE_WINDOW: Duration = Duration::from_secs(10);

struct Pending {
    notice: Notice,
    started: Instant,
}

impl Pending {
    fn new(notice: Notice) -> Self {
        Self {
            notice,
            started: Instant::now(),
        }
    }

    fn due_at(&self) -> Instant {
        self.started + MERGE_WINDOW
    }

    fn add(&mut self, other: Notice) {
        self.notice.merged.push(super::MergedAccount {
            id: other.account_id,
            login: other.account_login,
        });
    }
}

// ! The task that sends each held notice once its window closes runs only while one waits: it
// sleeps until the earliest window ends and stops once nothing is held, started again by the
// next held notice. Both live under one lock so a notice never lands between its last look and
// its stop.
#[derive(Default)]
struct Held {
    pending: HashMap<String, Pending>,
    task: Option<AbortHandle>,
}

pub(super) struct Merging {
    held: Mutex<Held>,
    told: Mutex<Recent>,
}

impl Merging {
    pub(super) fn new(horizon: Duration) -> Self {
        Self {
            held: Mutex::new(Held::default()),
            told: Mutex::new(Recent::new(horizon)),
        }
    }
}

// ! The keys of the notices told lately: every target that tells a `group_key`'s notice (the
// app's desktop and browser ones too) tells it once within `horizon` of the first.
pub struct Recent {
    horizon: Duration,
    seen: HashMap<String, Instant>,
}

impl Recent {
    pub fn new(horizon: Duration) -> Self {
        Self {
            horizon,
            seen: HashMap::new(),
        }
    }

    // ! `true` for a key not told within the horizon, which is told from now on.
    pub fn first(&mut self, key: &str) -> bool {
        let now = Instant::now();
        let horizon = self.horizon;

        self.seen.retain(|_, at| now.duration_since(*at) < horizon);

        if self.seen.contains_key(key) {
            return false;
        }

        self.seen.insert(key.to_owned(), now);

        true
    }
}

// ! Every enabled target gets its own clone of the notice, exactly as an ungrouped one would.
pub(super) fn push_now<K: RequestKind>(shared: &Arc<Shared<K>>, notice: Notice) {
    let targets: Vec<NotificationTarget> = NotificationTarget::ALL
        .into_iter()
        .filter(|target| shared.enabled(*target))
        .collect();

    if targets.is_empty() {
        return;
    }

    let queues = shared.queues.get_or_init(|| Queues::start(shared));

    for target in targets {
        queues.push(target, notice.clone());
    }
}

// ! The title a merged notice shows: the account count, after dropping whichever one of its
// accounts the first notice named (`notice.title` reads "on {account}'s list" for a single
// account; several of them share no one account to name). Every merged notice shares the same
// channel by construction (`group_key` carries it): its `context` still names it, capitalized,
// where a single account's title no longer can be reused as is. Only whether it is now live or
// gone comes from `group_key`'s own kind prefix.
pub(super) fn finalize(brand: &'static super::Brand, mut notice: Notice) -> Notice {
    if notice.merged.is_empty() {
        return notice;
    }

    let count = (1 + notice.merged.len()).to_string();

    if let Some(channel) = notice
        .context
        .channel_name
        .clone()
        .or_else(|| notice.context.channel.clone())
    {
        let key = match notice.group_key.as_deref() {
            Some(key) if key.starts_with("STREAM_OFFLINE") => "ev_offline",
            _ => "ev_online",
        };

        notice.title = (brand.text)(notice.language, key, &[("channel", &channel)]);
    }

    notice.title = (brand.text)(
        notice.language,
        "notify_merged_accounts",
        &[("title", &notice.title), ("count", &count)],
    );

    // ! The chosen line was written for the first account alone: a merged notice reads its own
    // title there instead, the same way a line showing no text does.
    if let Layout::Line { line, .. } = &mut notice.layout {
        notice.mentions = line.mentions().cloned().collect();
        *line = Line::sentence("", &notice.title);
    }

    notice
}

// ! Queued under its `group_key` instead of being sent at once: this account's own notice joins
// any other already waiting for the same key, or starts a new wait, and the task that sends it
// when none runs.
pub(super) fn notify<K: RequestKind>(shared: &Arc<Shared<K>>, key: String, notice: Notice) {
    let mut held = locked(&shared.merging.held);

    match held.pending.get_mut(&key) {
        Some(entry) => entry.add(notice),
        None if !locked(&shared.merging.told).first(&key) => {
            tracing::debug!(key, "a notice already told by another account is dropped");
        }
        None => {
            held.pending.insert(key, Pending::new(notice));

            if held.task.is_none() {
                held.task = Some(tokio::spawn(send_when_due(shared.clone())).abort_handle());
            }
        }
    }
}

async fn send_when_due<K: RequestKind>(shared: Arc<Shared<K>>) {
    loop {
        let next = {
            let mut held = locked(&shared.merging.held);
            let next = held.pending.values().map(Pending::due_at).min();

            if next.is_none() {
                held.task = None;
            }

            next
        };
        let Some(next) = next else {
            return;
        };

        tokio::time::sleep_until(next).await;

        let now = Instant::now();
        let due: Vec<Notice> = {
            let mut held = locked(&shared.merging.held);
            let keys: Vec<String> = held
                .pending
                .iter()
                .filter(|(_, entry)| entry.due_at() <= now)
                .map(|(key, _)| key.clone())
                .collect();

            keys.into_iter()
                .filter_map(|key| held.pending.remove(&key))
                .map(|entry| entry.notice)
                .collect()
        };

        for notice in due {
            push_now(&shared, finalize(shared.brand, notice));
        }
    }
}

// ! At shutdown: every notice still held goes to its targets now, as merged as it got, and the
// task that waited for it stops.
pub(super) fn send_held<K: RequestKind>(shared: &Arc<Shared<K>>) {
    let held: Vec<Notice> = {
        let mut held = locked(&shared.merging.held);

        if let Some(task) = held.task.take() {
            task.abort();
        }

        held.pending
            .drain()
            .map(|(_, entry)| entry.notice)
            .collect()
    };

    for notice in held {
        push_now(shared, finalize(shared.brand, notice));
    }
}
