use std::collections::{HashMap, HashSet};
use std::time::Duration;

use jiff::Timestamp;

use crate::domain::{BenefitKind, Campaign};

use super::{
    PROGRESS_STALL_MINUTES, SET_ASIDE_ENDING_SOON, SET_ASIDE_FIRST_RETRY, SET_ASIDE_RETRY,
    SET_ASIDE_RETRY_ENDING_SOON,
};

const PROGRESS_STALL_SECONDS: u64 = PROGRESS_STALL_MINUTES as u64 * 60;

pub(super) type SetAside = HashMap<String, CampaignWatch>;

// ! The retry wait doubles with every consecutive stall that still shows no
// progress, capped here; a real progress resets it back to `SET_ASIDE_RETRY`.
const SET_ASIDE_RETRY_CAP: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);
const SET_ASIDE_BACKOFF_MAX: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CampaignWatch {
    fingerprint: Option<(String, u32)>,
    // ! Watch time Kick credited to the campaign's watch, never a count of
    // reads: a manual refresh adds nothing.
    seconds_without_progress: u64,
    watched_since_observed: u64,
    set_aside_until: Option<Timestamp>,
    pending_retry: bool,
    // ! Whether this campaign was set aside since its last real progress:
    // the first stall of a streak retries soon (the account could simply be
    // watching this Drop's stream itself, elsewhere), every one after that
    // doubles the backoff.
    ever_set_aside: bool,
    // ! How many consecutive stalls this campaign has gone through since its
    // last real progress: 0 waits `SET_ASIDE_RETRY`, doubling up to the cap.
    backoff_level: u32,
    // ! A notification was already sent for the stall streak in progress: a
    // later retry attempt still failing is set aside again, silently.
    notified: bool,
}

impl CampaignWatch {
    fn record_watch(&mut self, credited: Duration) {
        self.watched_since_observed = self
            .watched_since_observed
            .saturating_add(credited.as_secs());
    }

    // ! A lift (natural expiry, fresh progress, or a finished sibling of the
    // same category) flags a pending retry: the next time this campaign
    // gets a Drop slot, that slot assignment clears the flag and announces
    // the retry, however many plans it waited behind another campaign first.
    fn lift(&mut self) {
        if self.set_aside_until.take().is_some() {
            self.pending_retry = true;
        }
    }

    // ! A change in the drop or its minutes is real progress: it clears a
    // pending or active set-aside and resets the stall count and backoff.
    // `Some` names the retry time, whether this is its first set-aside,
    // and whether a notification for this stall streak is still due.
    fn observe(
        &mut self,
        drop_id: &str,
        current_minutes: u32,
        ends_at: Timestamp,
        now: Timestamp,
    ) -> Option<(Timestamp, bool, bool)> {
        let fingerprint = Some((drop_id.to_owned(), current_minutes));
        let watched = std::mem::take(&mut self.watched_since_observed);

        if self.fingerprint != fingerprint {
            self.fingerprint = fingerprint;
            self.seconds_without_progress = 0;
            self.backoff_level = 0;
            self.notified = false;
            self.ever_set_aside = false;
            self.lift();

            return None;
        }

        if self.set_aside_until.is_some_and(|at| at > now) {
            return None;
        }

        self.lift();
        self.seconds_without_progress += watched;

        if self.seconds_without_progress < PROGRESS_STALL_SECONDS {
            return None;
        }

        let first = !self.ever_set_aside;
        let retry_at = retry_time(ends_at, now, first, self.backoff_level)?;
        let notify = !self.notified;

        self.set_aside_until = Some(retry_at);
        self.seconds_without_progress = 0;
        self.ever_set_aside = true;

        // ! The first stall's short retry is a probe ("maybe watching
        // elsewhere"), not a rung on the backoff ladder: it starts at the
        // base wait, the stall right after it.
        if !first {
            self.backoff_level = (self.backoff_level + 1).min(SET_ASIDE_BACKOFF_MAX);
        }

        self.notified = true;

        Some((retry_at, first, notify))
    }
}

// ! Never past the campaign's end; a campaign already over has nothing left to retry.
pub(super) fn retry_time(
    ends_at: Timestamp,
    now: Timestamp,
    first: bool,
    backoff_level: u32,
) -> Option<Timestamp> {
    let left = ends_at.duration_since(now);

    if left <= jiff::SignedDuration::ZERO {
        return None;
    }

    // ! A campaign in its last day starts its ladder lower, never without one: a campaign that is
    // never credited would otherwise take the slot back every hour until it ends.
    let wait = if left <= SET_ASIDE_ENDING_SOON {
        set_aside_wait(SET_ASIDE_RETRY_ENDING_SOON, backoff_level)
    } else if first {
        SET_ASIDE_FIRST_RETRY
    } else {
        set_aside_wait(SET_ASIDE_RETRY, backoff_level)
    };

    Some((now + wait).min(ends_at))
}

// ! Doubles the base wait with every consecutive stall, capped.
fn set_aside_wait(base: jiff::SignedDuration, backoff_level: u32) -> jiff::SignedDuration {
    let multiplier: i32 = 1 << backoff_level.min(SET_ASIDE_BACKOFF_MAX);

    (base * multiplier).min(SET_ASIDE_RETRY_CAP)
}

pub(super) fn record_watch(set_aside: &mut SetAside, campaign_id: &str, credited: Duration) {
    set_aside
        .entry(campaign_id.to_owned())
        .or_default()
        .record_watch(credited);
}

// ! Consumed once, by whichever plan first gives this campaign a Drop slot:
// a campaign still queued behind another one keeps the flag across every
// plan in between.
pub(super) fn take_pending_retry(set_aside: &mut SetAside, campaign_id: &str) -> bool {
    set_aside
        .get_mut(campaign_id)
        .is_some_and(|watch| std::mem::take(&mut watch.pending_retry))
}

// ! Every known campaign's own progress is watched here, not just the one
// currently mined: a repeated drop's period can move while this account
// briefly is not the one credited. Kick answers every campaign's progress
// in one bulk read, so none of them is ever stale relative to another.
pub(super) fn observe_all(
    set_aside: &mut SetAside,
    campaigns: &HashMap<String, Campaign>,
    excluded: &[String],
    reward_priority: &[BenefitKind],
    lifted_categories: &HashSet<String>,
    now: Timestamp,
) -> Vec<(String, String, Timestamp, bool, bool)> {
    set_aside.retain(|id, _| campaigns.contains_key(id));

    // ! If Kick credited a sibling campaign of the same category instead,
    // and that sibling just finished in this pass (a real transition, not
    // one still finished from before), there is nothing left for this one
    // to wait for: lift its set-aside now. Applied before the stall
    // evaluation below, so a set-aside just made in this very pass stays.
    for (campaign_id, watch) in set_aside.iter_mut() {
        if watch.set_aside_until.is_none() {
            continue;
        }

        let Some(campaign) = campaigns.get(campaign_id) else {
            continue;
        };

        if !lifted_categories.contains(&campaign.category.id) {
            continue;
        }

        watch.lift();
        watch.seconds_without_progress = 0;
    }

    campaigns
        .values()
        .filter_map(|campaign| {
            let drop = campaign.next_drop(now, excluded, reward_priority)?;
            let (retry_at, first, notify) = set_aside
                .entry(campaign.id.clone())
                .or_default()
                .observe(&drop.id, drop.current_minutes, campaign.ends_at, now)?;

            Some((
                campaign.id.clone(),
                drop.id.clone(),
                retry_at,
                first,
                notify,
            ))
        })
        .collect()
}

// ! Called from `apply_plan`, right before `active()` reads the live clock:
// a retry time already passed is lifted here, flagging a pending retry, so
// the very same plan that reclaims the slot also announces it. Without
// this, the slot could be reclaimed up to a tick (20 s) before the next
// progress read (up to 5 min later) would otherwise call `lift()` through
// `observe()`, and the retry would surface late, on an unrelated plan.
pub(super) fn expire(set_aside: &mut SetAside, now: Timestamp) {
    for watch in set_aside.values_mut() {
        if watch.set_aside_until.is_some_and(|at| at <= now) {
            watch.lift();
        }
    }
}

// ! Filtered live by `now`: an expired entry stops blocking immediately,
// not at the next progress read.
pub(super) fn active(set_aside: &SetAside, now: Timestamp) -> HashMap<String, Timestamp> {
    set_aside
        .iter()
        .filter_map(|(id, watch)| {
            watch
                .set_aside_until
                .filter(|at| *at > now)
                .map(|at| (id.clone(), at))
        })
        .collect()
}
