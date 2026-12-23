// ! The Drops an account waits for its user to claim: which ones were told, so none is ever told
// twice, and which ones get their single reminder before their campaign ends. The app stores the
// state as it is and turns each `ReadyNotice` into its own event.

use std::collections::BTreeMap;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

pub const REMINDER_HOURS: u32 = 24;
const REMINDER: SignedDuration = SignedDuration::from_hours(REMINDER_HOURS as i64);
// ! A Drop missing from one read of the inventory comes back with the next: what was told of it is
// kept well past the last moment it can be claimed.
const KEPT_AFTER_END: SignedDuration = SignedDuration::from_hours(7 * 24);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DropReadyNotice {
    #[default]
    Each,
    Campaign,
}

// ! A Drop to claim, as the account's last read shows it. `key` names this very gain: a Drop
// given again later has another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingDrop {
    pub key: String,
    pub campaign_id: String,
    pub drop_id: String,
    pub ends_at: Timestamp,
    // ! Nothing is left to watch in its campaign.
    pub campaign_ready: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadyNoticeKind {
    Ready,
    CampaignReady,
    Reminder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyNotice<'a> {
    pub kind: ReadyNoticeKind,
    // ! Never empty.
    pub drops: Vec<&'a WaitingDrop>,
}

impl ReadyNotice<'_> {
    pub fn ends_at(&self) -> Timestamp {
        self.drops
            .iter()
            .map(|drop| drop.ends_at)
            .min()
            .unwrap_or(Timestamp::MAX)
    }

    // ! The one campaign they all belong to.
    pub fn campaign_id(&self) -> Option<&str> {
        let first = self.drops.first()?.campaign_id.as_str();

        self.drops
            .iter()
            .all(|drop| drop.campaign_id == first)
            .then_some(first)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct KnownDrop {
    since: Timestamp,
    ends_at: Timestamp,
    told: bool,
    reminded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReadyDrops {
    // ! The first read of an account only learns what already waits there.
    read: bool,
    drops: BTreeMap<String, KnownDrop>,
}

impl ReadyDrops {
    // ! `claimed` says whether the Drop of that key is known to be claimed: only then is it
    // forgotten before its time.
    pub fn read<'a>(
        &mut self,
        now: Timestamp,
        mode: DropReadyNotice,
        waiting: &'a [WaitingDrop],
        claimed: impl Fn(&str) -> bool,
    ) -> Vec<ReadyNotice<'a>> {
        let first = !std::mem::replace(&mut self.read, true);

        self.drops
            .retain(|key, drop| now < drop.ends_at + KEPT_AFTER_END && !claimed(key));

        for drop in waiting {
            self.drops
                .entry(drop.key.clone())
                .or_insert(KnownDrop {
                    since: now,
                    ends_at: drop.ends_at,
                    told: first,
                    reminded: false,
                })
                .ends_at = drop.ends_at;
        }

        let mut notices = self.ready(mode, waiting);
        let told: Vec<&str> = notices
            .iter()
            .flat_map(|notice| notice.drops.iter().map(|drop| drop.key.as_str()))
            .collect();
        let mut reminders: Vec<ReadyNotice<'a>> = Vec::new();

        for drop in waiting {
            let Some(known) = self.drops.get_mut(&drop.key) else {
                continue;
            };
            let remind_at = drop.ends_at - REMINDER;

            if known.reminded || known.since > remind_at || now < remind_at || now >= drop.ends_at {
                continue;
            }

            known.reminded = true;

            // ! Just told, its end with it.
            if told.contains(&drop.key.as_str()) {
                continue;
            }

            match reminders
                .iter_mut()
                .find(|notice| notice.ends_at() == drop.ends_at)
            {
                Some(notice) => notice.drops.push(drop),
                None => reminders.push(ReadyNotice {
                    kind: ReadyNoticeKind::Reminder,
                    drops: vec![drop],
                }),
            }
        }

        notices.extend(reminders);

        notices
    }

    fn ready<'a>(
        &mut self,
        mode: DropReadyNotice,
        waiting: &'a [WaitingDrop],
    ) -> Vec<ReadyNotice<'a>> {
        let mut notices: Vec<ReadyNotice<'a>> = Vec::new();

        for drop in waiting {
            let told = self.drops.get(&drop.key).is_none_or(|known| known.told);

            match mode {
                DropReadyNotice::Each if told => {}
                DropReadyNotice::Each => match notices.first_mut() {
                    Some(notice) => notice.drops.push(drop),
                    None => notices.push(ReadyNotice {
                        kind: ReadyNoticeKind::Ready,
                        drops: vec![drop],
                    }),
                },
                DropReadyNotice::Campaign => {
                    if !drop.campaign_ready
                        || notices
                            .iter()
                            .any(|notice| notice.campaign_id() == Some(&drop.campaign_id))
                    {
                        continue;
                    }

                    let drops: Vec<&WaitingDrop> = waiting
                        .iter()
                        .filter(|other| other.campaign_id == drop.campaign_id)
                        .collect();

                    if drops
                        .iter()
                        .any(|drop| self.drops.get(&drop.key).is_some_and(|known| !known.told))
                    {
                        notices.push(ReadyNotice {
                            kind: ReadyNoticeKind::CampaignReady,
                            drops,
                        });
                    }
                }
            }
        }

        for drop in notices.iter().flat_map(|notice| &notice.drops) {
            if let Some(known) = self.drops.get_mut(&drop.key) {
                known.told = true;
            }
        }

        notices
    }
}
