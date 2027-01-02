use std::collections::{HashMap, HashSet};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use miner_kit::account::sheet::ProblemCode;
use tokio::time::Instant;

use crate::domain::Campaign;

// ! A refused or unconfirmed claim is retried after a growing delay, never
// at every 20-second tick: 15 minutes after
// the first refusal, an hour after every one since.
const FIRST_RETRY_DELAY: SignedDuration = SignedDuration::from_secs(15 * 60);
const RETRY_DELAY: SignedDuration = SignedDuration::from_secs(60 * 60);

// ! A claim that fails (an error, not a refusal) is sent again after a wait
// that doubles at each failure in a row, never at every pass.
const FAILED_CLAIM_RETRY: Duration = Duration::from_secs(2 * 60);
const FAILED_CLAIM_RETRY_MAX: Duration = Duration::from_secs(60 * 60);

struct FailedClaim {
    failures: u32,
    retry_at: Instant,
}

// ! Why a drop's claim stays undelivered: Kick asks for the game account's link, refused it, or
// took it without it ever showing in the account's progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RefusalKind {
    NeedsLink,
    Refused,
    Unconfirmed,
}

#[derive(Clone, Copy)]
struct Refusal {
    linked: Option<bool>,
    next_retry_at: Timestamp,
    kind: RefusalKind,
}

fn next_retry(now: Timestamp, attempts: u32) -> Timestamp {
    now + if attempts <= 1 {
        FIRST_RETRY_DELAY
    } else {
        RETRY_DELAY
    }
}

// ! (campaign id, reward id), as Kick's own claim and progress name a Drop: a reward's id alone may
// be shared by two campaigns, each with its own progress and claim.
type DropKey = (String, String);

fn key(campaign_id: &str, drop_id: &str) -> DropKey {
    (campaign_id.to_owned(), drop_id.to_owned())
}

fn known(campaigns: &HashMap<String, Campaign>, (campaign_id, drop_id): &DropKey) -> bool {
    campaigns
        .get(campaign_id)
        .is_some_and(|campaign| campaign.drops.iter().any(|drop| &drop.id == drop_id))
}

#[derive(Default)]
pub(super) struct ClaimRegistry {
    drops: HashSet<DropKey>,
    refused: HashMap<DropKey, Refusal>,
    // ! Counted separately from `Refusal` itself, which is replaced wholesale
    // on every retry: this one only grows, so the delay keeps lengthening.
    attempts: HashMap<DropKey, u32>,
    pub finished: HashSet<String>,
    // ! An unlinked campaign's drop never becomes `claimed`: told once, not every tick.
    told_unlinked: HashSet<DropKey>,
    failed: HashMap<DropKey, FailedClaim>,
    // ! Drops whose last claim Kick answered with a refusal (`Error::ClaimRefused`), until one goes
    // through.
    rejected: HashSet<DropKey>,
}

impl ClaimRegistry {
    pub fn claimed(&self, campaign_id: &str, drop_id: &str) -> bool {
        self.drops.contains(&key(campaign_id, drop_id))
    }

    pub fn note_claimed(&mut self, campaign_id: &str, drop_id: &str) {
        let drop = key(campaign_id, drop_id);

        self.refused.remove(&drop);
        self.attempts.remove(&drop);
        self.failed.remove(&drop);
        self.rejected.remove(&drop);
        self.drops.insert(drop);
    }

    pub fn claim_due(&self, campaign_id: &str, drop_id: &str, now: Instant) -> bool {
        self.failed
            .get(&key(campaign_id, drop_id))
            .is_none_or(|failed| now >= failed.retry_at)
    }

    pub fn claim_failed(&mut self, campaign_id: &str, drop_id: &str, now: Instant) {
        let failed = self
            .failed
            .entry(key(campaign_id, drop_id))
            .or_insert(FailedClaim {
                failures: 0,
                retry_at: now,
            });

        failed.failures = failed.failures.saturating_add(1);

        let wait = FAILED_CLAIM_RETRY
            .saturating_mul(1 << (failed.failures - 1).min(8))
            .min(FAILED_CLAIM_RETRY_MAX);

        failed.retry_at = now + wait;
    }

    pub fn claim_answered(&mut self, campaign_id: &str, drop_id: &str) {
        let drop = key(campaign_id, drop_id);

        self.failed.remove(&drop);
        self.rejected.remove(&drop);
    }

    pub fn claim_rejected(&mut self, campaign_id: &str, drop_id: &str) {
        self.rejected.insert(key(campaign_id, drop_id));
    }

    // ! Drops and campaigns the account no longer reads are never asked about again.
    pub fn forget_stale(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.drops.retain(|drop| known(campaigns, drop));
        self.finished
            .retain(|campaign_id| campaigns.contains_key(campaign_id));
    }

    pub fn forget_stale_failures(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.failed.retain(|drop, _| known(campaigns, drop));
        self.rejected.retain(|drop| known(campaigns, drop));
    }

    // ! Whether a refused or unconfirmed drop is due for another attempt:
    // not refused at all, or its backoff has elapsed.
    pub fn due_for_retry(&self, campaign_id: &str, drop_id: &str, now: Timestamp) -> bool {
        self.refused
            .get(&key(campaign_id, drop_id))
            .is_none_or(|refusal| now >= refusal.next_retry_at)
    }

    // ! Kick refuses it again at every progress read until the game account is linked: told
    // once per refusal, and retried only once its backoff elapses (or sooner, if `linked`
    // changed since: see `forget_stale_refusals`).
    pub fn refuse(
        &mut self,
        campaign_id: &str,
        drop_id: &str,
        linked: Option<bool>,
        kind: RefusalKind,
        now: Timestamp,
    ) -> bool {
        let attempts = self.attempts.entry(key(campaign_id, drop_id)).or_insert(0);
        *attempts += 1;

        self.refused
            .insert(
                key(campaign_id, drop_id),
                Refusal {
                    linked,
                    next_retry_at: next_retry(now, *attempts),
                    kind,
                },
            )
            .is_none()
    }

    // ! What keeps a drop's claim from reaching the account, as the site's sheet names it. A claim
    // Kick took but never shows reads as refused: Kick has no inventory of its own to miss it in.
    pub fn claim_problem(&self, campaign_id: &str, drop_id: &str) -> Option<ProblemCode> {
        match self
            .refused
            .get(&key(campaign_id, drop_id))
            .map(|refusal| refusal.kind)
        {
            Some(RefusalKind::NeedsLink) => Some(ProblemCode::AccountLinkRequired),
            Some(RefusalKind::Refused | RefusalKind::Unconfirmed) => {
                Some(ProblemCode::ClaimRefused)
            }
            None => self
                .rejected
                .contains(&key(campaign_id, drop_id))
                .then_some(ProblemCode::ClaimRefused),
        }
    }

    pub fn forget_stale_refusals(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.refused.retain(|drop, refusal| {
            let still_matches = known(campaigns, drop)
                && campaigns
                    .get(&drop.0)
                    .is_some_and(|campaign| campaign.linked == refusal.linked);

            if !still_matches {
                self.attempts.remove(drop);
            }

            still_matches
        });
    }

    pub fn refused_drops(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.refused.keys().map(|(_, id)| id.clone()).collect();

        ids.sort();
        ids.dedup();

        ids
    }

    pub fn finish(&mut self, campaign_id: &str) -> bool {
        self.finished.insert(campaign_id.to_owned())
    }

    pub fn tell_unlinked(&mut self, campaign_id: &str, drop_id: &str) -> bool {
        self.told_unlinked.insert(key(campaign_id, drop_id))
    }

    pub fn told_unlinked(&self, campaign_id: &str, drop_id: &str) -> bool {
        self.told_unlinked.contains(&key(campaign_id, drop_id))
    }

    pub fn forget_stale_told_unlinked(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.told_unlinked.retain(|drop| known(campaigns, drop));
    }
}
