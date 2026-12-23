// ! « Add the channels I follow »: an account's channel list kept in step with the channels it
// follows on the platform. The app reads the follow list and stores the outcome; what enters the
// list, what leaves it and what a page's save means for it is decided here.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

// ! A follow list read empty right after one with channels is taken for a failed read, until
// another one this much later says the same.
const EMPTY_CONFIRMED_AFTER: SignedDuration = SignedDuration::from_mins(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum FollowSyncInterval {
    Minutes30,
    Hours1,
    #[default]
    Hours6,
    Hours24,
}

impl FollowSyncInterval {
    pub fn period(self) -> Duration {
        Duration::from_secs(match self {
            Self::Minutes30 => 30 * 60,
            Self::Hours1 => 60 * 60,
            Self::Hours6 => 6 * 60 * 60,
            Self::Hours24 => 24 * 60 * 60,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Followed {
    // ! The platform's own id, what stays when a channel is renamed; none where the platform gives none.
    pub id: Option<String>,
    pub login: String,
}

// ! `complete`: every page was read and every entry understood. A list cut anywhere still names
// channels to add, never one to take out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FollowList {
    pub channels: Vec<Followed>,
    pub complete: bool,
}

// ! An entry of the app's channel list; `Options` are the ones the group setting gives.
pub trait Listed: Clone {
    // ! How many channels the sync adds by itself in all; those already there stay.
    const SYNCED_MAX: Option<usize> = None;

    type Options: Serialize + DeserializeOwned;

    fn added(login: &str, options: &Self::Options) -> Self;
    fn login(&self) -> &str;
    fn set_login(&mut self, login: String);
    fn options(&self) -> Self::Options;
    fn set_options(&mut self, options: Self::Options);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum MarkState {
    Added,
    // ! Never added again, until the user adds it.
    RemovedByHand,
    // ! Taken out because it was unfollowed, remembered until the next run: a page still holding
    // the list from before never puts it back.
    Left,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Mark {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    state: MarkState,
    // ! The options changed by hand on this channel, by path (`chat`, `predictions.percentage`):
    // the group setting leaves them alone.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    own: BTreeSet<String>,
    revision: u32,
}

impl Mark {
    fn left(revision: u32) -> Self {
        Self {
            id: None,
            state: MarkState::Left,
            own: BTreeSet::new(),
            revision,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "FollowSyncRunType"))]
pub struct FollowSyncRun {
    pub at: Timestamp,
    // ! The follow list could not be read: nothing changed.
    pub failed: bool,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    // ! The most channels the sync adds by itself, when some followed ones were left out for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub capped_at: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "SyncedChannelType"))]
pub struct SyncedChannel {
    pub login: String,
    // ! The options changed by hand on it, by path: the group setting leaves them alone.
    pub own: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "FollowSyncViewType"))]
pub struct FollowSyncView {
    pub running: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub last: Option<FollowSyncRun>,
    pub channels: Vec<SyncedChannel>,
}

// ! What the sync remembers of one account, apart from its settings: they are copied from an
// account to another, this never is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FollowSyncState {
    marks: BTreeMap<String, Mark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last: Option<FollowSyncRun>,
    #[serde(skip_serializing_if = "Option::is_none")]
    empty_since: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    // ! Whether the list changed.
    Applied { changed: bool },
    // ! Read empty right after a list with channels: nothing changed.
    Doubtful,
}

// ! One save of the settings: the list as stored, as the page sent it, and what else it carries.
pub struct Save<'a, T: Listed> {
    pub stored: &'a [T],
    pub options: &'a T::Options,
    pub enabled: bool,
    // ! The list's revision the page's copy was made from; 0 for a list that comes from elsewhere
    // (another account, a file).
    pub seen: u32,
}

impl FollowSyncState {
    pub fn view(&self, running: bool) -> FollowSyncView {
        FollowSyncView {
            running,
            last: self.last.clone(),
            channels: self
                .marks
                .iter()
                .filter(|(_, mark)| mark.state == MarkState::Added)
                .map(|(login, mark)| SyncedChannel {
                    login: login.clone(),
                    own: mark.own.iter().cloned().collect(),
                })
                .collect(),
        }
    }

    pub fn due(&self, interval: FollowSyncInterval, now: Timestamp) -> bool {
        self.last.as_ref().is_none_or(|last| {
            let since = now.duration_since(last.at);

            since.is_negative() || since.unsigned_abs() >= interval.period()
        })
    }

    pub fn last_at(&self) -> Option<Timestamp> {
        self.last.as_ref().map(|last| last.at)
    }

    // ! Turned on: the first run comes at once, whenever the last one was.
    pub fn restart(&mut self) {
        self.last = None;
    }

    pub fn failed(&mut self, now: Timestamp) {
        self.last = Some(FollowSyncRun {
            at: now,
            failed: true,
            added: Vec::new(),
            removed: Vec::new(),
            capped_at: None,
        });
    }

    // ! `revision`: the one the list takes if it changes. `id_of`: the platform's id of a listed
    // channel, where the app knows it.
    pub fn run<T: Listed>(
        &mut self,
        list: &mut Vec<T>,
        options: &T::Options,
        follows: &FollowList,
        revision: u32,
        id_of: impl Fn(&str) -> Option<String>,
        now: Timestamp,
    ) -> Outcome {
        let holds = |marks: &BTreeMap<String, Mark>| {
            marks.values().any(|mark| mark.state == MarkState::Added)
        };

        if follows.channels.is_empty() && follows.complete && holds(&self.marks) {
            let since = *self.empty_since.get_or_insert(now);

            if now.duration_since(since) < EMPTY_CONFIRMED_AFTER {
                self.failed(now);

                return Outcome::Doubtful;
            }
        }

        self.empty_since = None;
        self.marks.retain(|_, mark| mark.state != MarkState::Left);

        let renamed = self.follow_renames(list, follows, revision, &id_of);
        let removed = if follows.complete {
            self.take_out(list, follows, revision)
        } else {
            Vec::new()
        };
        let (added, cut) = self.bring_in(list, options, follows, revision);
        let changed = renamed || !removed.is_empty() || !added.is_empty();

        self.last = Some(FollowSyncRun {
            at: now,
            failed: false,
            added,
            removed,
            capped_at: T::SYNCED_MAX
                .filter(|_| cut)
                .and_then(|most| u32::try_from(most).ok()),
        });

        Outcome::Applied { changed }
    }

    // ! A renamed channel keeps its place, its options and its mark.
    fn follow_renames<T: Listed>(
        &mut self,
        list: &mut Vec<T>,
        follows: &FollowList,
        revision: u32,
        id_of: &impl Fn(&str) -> Option<String>,
    ) -> bool {
        let logins: HashSet<&str> = follows.channels.iter().map(|c| c.login.as_str()).collect();
        let by_id: HashMap<&str, &str> = follows
            .channels
            .iter()
            .filter_map(|channel| Some((channel.id.as_deref()?, channel.login.as_str())))
            .collect();
        let current = |login: &str, id: Option<&str>| {
            (!logins.contains(login))
                .then(|| by_id.get(id?).map(|now| (*now).to_owned()))
                .flatten()
        };
        let moved: Vec<(String, String)> = self
            .marks
            .iter()
            .filter_map(|(login, mark)| Some((login.clone(), current(login, mark.id.as_deref())?)))
            .chain(
                list.iter()
                    .filter(|entry| !self.marks.contains_key(entry.login()))
                    .filter_map(|entry| {
                        let login = entry.login();

                        Some((login.to_owned(), current(login, id_of(login).as_deref())?))
                    }),
            )
            .collect();
        let mut changed = false;

        for (old, new) in moved {
            let taken = list.iter().any(|entry| entry.login() == new);

            if let Some(mark) = self.marks.remove(&old) {
                let added = mark.state == MarkState::Added;

                if added {
                    self.marks.insert(old.clone(), Mark::left(revision));
                }

                if added && taken {
                    list.retain(|entry| entry.login() != old);
                    changed = true;

                    continue;
                }

                self.marks
                    .entry(new.clone())
                    .or_insert(Mark { revision, ..mark });
            }

            if taken {
                continue;
            }

            if let Some(entry) = list.iter_mut().find(|entry| entry.login() == old) {
                entry.set_login(new);
                changed = true;
            }
        }

        changed
    }

    fn take_out<T: Listed>(
        &mut self,
        list: &mut Vec<T>,
        follows: &FollowList,
        revision: u32,
    ) -> Vec<String> {
        let followed: HashSet<&str> = follows.channels.iter().map(|c| c.login.as_str()).collect();
        let mut removed = Vec::new();

        for (login, mark) in &mut self.marks {
            if mark.state == MarkState::Added && !followed.contains(login.as_str()) {
                *mark = Mark::left(revision);
                removed.push(login.clone());
            }
        }

        let gone: HashSet<&str> = removed.iter().map(String::as_str).collect();

        list.retain(|entry| !gone.contains(entry.login()));

        removed
    }

    fn bring_in<T: Listed>(
        &mut self,
        list: &mut Vec<T>,
        options: &T::Options,
        follows: &FollowList,
        revision: u32,
    ) -> (Vec<String>, bool) {
        let mut listed: HashSet<String> =
            list.iter().map(|entry| entry.login().to_owned()).collect();
        let mut added = Vec::new();
        let mut cut = false;
        let mut synced = self
            .marks
            .values()
            .filter(|mark| mark.state == MarkState::Added)
            .count();

        for channel in &follows.channels {
            let kept_out = self
                .marks
                .get(&channel.login)
                .is_some_and(|mark| mark.state == MarkState::RemovedByHand);

            if kept_out {
                continue;
            }

            if !listed.insert(channel.login.clone()) {
                if let Some(mark) = self.marks.get_mut(&channel.login) {
                    mark.id = channel.id.clone().or(mark.id.take());
                }

                continue;
            }

            if T::SYNCED_MAX.is_some_and(|most| synced >= most) {
                cut = true;

                continue;
            }

            synced += 1;
            list.push(T::added(&channel.login, options));
            self.marks.insert(
                channel.login.clone(),
                Mark {
                    id: channel.id.clone(),
                    state: MarkState::Added,
                    own: BTreeSet::new(),
                    revision,
                },
            );
            added.push(channel.login.clone());
        }

        (added, cut)
    }

    // ! A save read against what the sync did: a channel gone from the list was removed by hand
    // only if the page knew of it, an option that differs was changed by hand, and every other
    // option of a synced channel follows the group setting.
    pub fn saved<T: Listed>(
        &mut self,
        list: &mut Vec<T>,
        save: &Save<'_, T>,
        id_of: impl Fn(&str) -> Option<String>,
    ) {
        let elsewhere = save.seen == 0;
        let template = leaves(&save.options);
        let sent: HashSet<String> = list.iter().map(|entry| entry.login().to_owned()).collect();
        let mut put_back: Vec<String> = Vec::new();
        let mut stale: HashSet<String> = HashSet::new();

        self.marks.retain(|login, mark| {
            let present = sent.contains(login);

            match mark.state {
                MarkState::Added if present => true,
                MarkState::Added if elsewhere || mark.revision > save.seen => {
                    if save.enabled {
                        put_back.push(login.clone());
                    }

                    save.enabled
                }
                MarkState::Added => {
                    mark.state = MarkState::RemovedByHand;
                    mark.own.clear();

                    true
                }
                MarkState::Left if present && !elsewhere && mark.revision > save.seen => {
                    stale.insert(login.clone());

                    true
                }
                MarkState::Left | MarkState::RemovedByHand => !present,
            }
        });

        list.retain(|entry| !stale.contains(entry.login()));

        for (at, kept) in save.stored.iter().enumerate() {
            if !put_back.iter().any(|login| login == kept.login()) {
                continue;
            }

            let place = save.stored[..at]
                .iter()
                .rev()
                .find_map(|before| list.iter().position(|e| e.login() == before.login()))
                .map_or(0, |place| place + 1);

            list.insert(place, kept.clone());
        }

        if save.enabled && !elsewhere {
            for gone in save.stored.iter().map(Listed::login) {
                if !sent.contains(gone) && !self.marks.contains_key(gone) {
                    self.marks.insert(
                        gone.to_owned(),
                        Mark {
                            id: id_of(gone),
                            state: MarkState::RemovedByHand,
                            own: BTreeSet::new(),
                            revision: save.seen,
                        },
                    );
                }
            }
        }

        let stored: HashMap<&str, &T> = save.stored.iter().map(|s| (s.login(), s)).collect();

        for entry in list.iter_mut() {
            let Some(mark) = self
                .marks
                .get_mut(entry.login())
                .filter(|mark| mark.state == MarkState::Added)
            else {
                continue;
            };
            let options = leaves(&entry.options());

            if let Some(stored) = stored.get(entry.login()) {
                let before = leaves(&stored.options());

                for path in paths(&options, &before) {
                    if options.get(path) == before.get(path) {
                        continue;
                    }

                    if options.get(path) == template.get(path) {
                        mark.own.remove(path);
                    } else {
                        mark.own.insert(path.to_owned());
                    }
                }
            }

            let next: BTreeMap<String, Value> = paths(&options, &template)
                .into_iter()
                .filter_map(|path| {
                    let source = if mark.own.contains(path) {
                        &options
                    } else {
                        &template
                    };

                    Some((path.to_owned(), source.get(path)?.clone()))
                })
                .collect();

            if next != options {
                if let Some(next) = from_leaves(next) {
                    entry.set_options(next);
                }
            }
        }
    }
}

fn paths<'a>(a: &'a BTreeMap<String, Value>, b: &'a BTreeMap<String, Value>) -> BTreeSet<&'a str> {
    a.keys().chain(b.keys()).map(String::as_str).collect()
}

// ! Each option on its own: a group of options (`predictions`) counts by its members, what they
// hold being one value.
fn leaves(options: &impl Serialize) -> BTreeMap<String, Value> {
    let mut found = BTreeMap::new();

    if let Ok(Value::Object(options)) = serde_json::to_value(options) {
        for (name, value) in options {
            match value {
                Value::Object(group) => {
                    found.extend(
                        group
                            .into_iter()
                            .map(|(member, value)| (format!("{name}.{member}"), value)),
                    );
                }
                value => {
                    found.insert(name, value);
                }
            }
        }
    }

    found
}

fn from_leaves<T: DeserializeOwned>(leaves: BTreeMap<String, Value>) -> Option<T> {
    let mut options = Map::new();

    for (path, value) in leaves {
        match path.split_once('.') {
            Some((group, member)) => {
                if let Value::Object(group) = options
                    .entry(group.to_owned())
                    .or_insert_with(|| Value::Object(Map::new()))
                {
                    group.insert(member.to_owned(), value);
                }
            }
            None => {
                options.insert(path, value);
            }
        }
    }

    serde_json::from_value(Value::Object(options))
        .inspect_err(|error| tracing::warn!(%error, "a synced channel's options were not set"))
        .ok()
}
