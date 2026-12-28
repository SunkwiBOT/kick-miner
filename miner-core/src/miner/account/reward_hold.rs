use super::*;

use serde::{Deserialize, Serialize};

use crate::kick::gamification::Streak;

// ! The time left to recharge once the Daily Reward is ready.
const HOLD: SignedDuration = SignedDuration::from_hours(3);
// ! Awake that long from the claim's hour, a few passes, or it is moved earlier in such steps.
const CLAIM_ROOM: SignedDuration = SignedDuration::from_mins(30);
const CLAIM_STEP: SignedDuration = SignedDuration::from_mins(15);
const UNREAD_PASSES: u32 = 3;

pub(crate) fn store_key(account_id: &str) -> String {
    format!("reward_hold:{account_id}")
}

// ! Kick ends a streak whose Daily Reward is claimed before the recharge: what is known of one of its
// days, kept over restarts so that none starts the wait again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct RewardHold {
    day_ends_at: Option<Timestamp>,
    ready_at: Option<Timestamp>,
    streak: LastRead,
    told: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum LastRead {
    // ! Not one answer that day, and the passes it was missed at with the reward ready.
    Unread(u32),
    Settled,
    // ! Its days, a missed one of which a recharge can still give back.
    Rechargeable(u32),
}

impl Default for LastRead {
    fn default() -> Self {
        Self::Unread(0)
    }
}

impl<T: KickApi> AccountMiner<T> {
    pub(super) fn note_streak_read(&mut self, streak: Option<&Streak>, day_ends_at: Timestamp) {
        if self.reward_hold.day_ends_at != Some(day_ends_at) {
            self.reward_hold = RewardHold {
                day_ends_at: Some(day_ends_at),
                ..RewardHold::default()
            };
        }

        if let Some(streak) = streak {
            self.reward_hold.streak = if streak.missed_days.is_some() {
                LastRead::Rechargeable(streak.current_streak)
            } else {
                LastRead::Settled
            };
        }
    }

    // ! The Daily Reward is ready: until when it waits, `None` once it is to be claimed.
    pub(super) fn hold_reward(
        &mut self,
        now: Timestamp,
        day_ends_at: Timestamp,
    ) -> Option<Timestamp> {
        let before = self.reward_hold.clone();
        let ready_at = *self.reward_hold.ready_at.get_or_insert(now);
        let until = self.reward_claimed_from(ready_at, now, day_ends_at);
        let held = now < until
            && match &mut self.reward_hold.streak {
                LastRead::Settled => false,
                LastRead::Rechargeable(_) => true,
                LastRead::Unread(passes) => {
                    *passes += 1;
                    *passes <= UNREAD_PASSES
                }
            };

        if let LastRead::Rechargeable(days) = self.reward_hold.streak {
            if held && self.reward_hold.told.replace(until) != Some(until) {
                self.tell_streak(
                    Notice::RewardHeld,
                    days,
                    until,
                    format!(
                        "Daily Reward on hold: a recharge can still save the day streak ({days})"
                    ),
                );
            }
        }

        if self.reward_hold != before {
            self.store_reward_hold();
        }

        held.then_some(until)
    }

    // ! Three hours after it is ready, within Kick's day, and before quiet hours that cover that
    // moment: asleep, the account claims nothing.
    pub(super) fn reward_claimed_from(
        &self,
        ready_at: Timestamp,
        now: Timestamp,
        day_ends_at: Timestamp,
    ) -> Timestamp {
        let latest = (ready_at + HOLD).min(day_ends_at - super::gamification::STREAK_WARNING);
        let pauses = self.context.quiet_hours.borrow().pauses(now, day_ends_at);

        std::iter::successors(Some(latest), |at| Some(*at - CLAIM_STEP))
            .take_while(|at| *at > now)
            .find(|at| pauses.watched(*at, *at + CLAIM_ROOM) >= CLAIM_ROOM)
            .unwrap_or(now)
    }

    fn store_reward_hold(&self) {
        let stored = serde_json::to_string(&self.reward_hold)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the Daily Reward's wait could not be stored");
        }
    }
}
