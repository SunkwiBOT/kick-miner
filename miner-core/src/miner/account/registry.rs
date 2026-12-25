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

#[derive(Default)]
pub(super) struct ClaimRegistry {
    pub drops: HashSet<String>,
    refused: HashMap<String, Refusal>,
    // ! Counted separately from `Refusal` itself, which is replaced wholesale
    // on every retry: this one only grows, so the delay keeps lengthening.
    attempts: HashMap<String, u32>,
    pub finished: HashSet<String>,
    // ! An unlinked campaign's drop never becomes `claimed`: told once, not every tick.
    told_unlinked: HashSet<String>,
    failed: HashMap<String, FailedClaim>,
    // ! Drops whose last claim Kick answered with a refusal (`Error::ClaimRefused`), until one goes
    // through.
    rejected: HashSet<String>,
}

impl ClaimRegistry {
    pub fn note_claimed(&mut self, drop_id: &str) {
        self.drops.insert(drop_id.to_owned());
        self.refused.remove(drop_id);
        self.attempts.remove(drop_id);
        self.failed.remove(drop_id);
        self.rejected.remove(drop_id);
    }

    pub fn claim_due(&self, drop_id: &str, now: Instant) -> bool {
        self.failed
            .get(drop_id)
            .is_none_or(|failed| now >= failed.retry_at)
    }

    pub fn claim_failed(&mut self, drop_id: &str, now: Instant) {
        let failed = self
            .failed
            .entry(drop_id.to_owned())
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

    pub fn claim_answered(&mut self, drop_id: &str) {
        self.failed.remove(drop_id);
        self.rejected.remove(drop_id);
    }

    pub fn claim_rejected(&mut self, drop_id: &str) {
        self.rejected.insert(drop_id.to_owned());
    }

    // ! Drops and campaigns the account no longer reads are never asked about again.
    pub fn forget_stale(&mut self, campaigns: &HashMap<String, Campaign>) {
        let known = |drop_id: &String| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        };

        self.drops.retain(known);
        self.finished
            .retain(|campaign_id| campaigns.contains_key(campaign_id));
    }

    pub fn forget_stale_failures(&mut self, campaigns: &HashMap<String, Campaign>) {
        let known = |drop_id: &String| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        };

        self.failed.retain(|drop_id, _| known(drop_id));
        self.rejected.retain(known);
    }

    // ! Whether a refused or unconfirmed drop is due for another attempt:
    // not refused at all, or its backoff has elapsed.
    pub fn due_for_retry(&self, drop_id: &str, now: Timestamp) -> bool {
        self.refused
            .get(drop_id)
            .is_none_or(|refusal| now >= refusal.next_retry_at)
    }

    // ! Kick refuses it again at every progress read until the game account is linked: told
    // once per refusal, and retried only once its backoff elapses (or sooner, if `linked`
    // changed since: see `forget_stale_refusals`).
    pub fn refuse(
        &mut self,
        drop_id: &str,
        linked: Option<bool>,
        kind: RefusalKind,
        now: Timestamp,
    ) -> bool {
        let attempts = self.attempts.entry(drop_id.to_owned()).or_insert(0);
        *attempts += 1;

        self.refused
            .insert(
                drop_id.to_owned(),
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
    pub fn claim_problem(&self, drop_id: &str) -> Option<ProblemCode> {
        match self.refused.get(drop_id).map(|refusal| refusal.kind) {
            Some(RefusalKind::NeedsLink) => Some(ProblemCode::AccountLinkRequired),
            Some(RefusalKind::Refused | RefusalKind::Unconfirmed) => {
                Some(ProblemCode::ClaimRefused)
            }
            None => self
                .rejected
                .contains(drop_id)
                .then_some(ProblemCode::ClaimRefused),
        }
    }

    pub fn forget_stale_refusals(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.refused.retain(|drop_id, refusal| {
            let still_matches = campaigns
                .values()
                .find(|c| c.drops.iter().any(|d| &d.id == drop_id))
                .is_some_and(|c| c.linked == refusal.linked);

            if !still_matches {
                self.attempts.remove(drop_id);
            }

            still_matches
        });
    }

    pub fn refused_drops(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.refused.keys().cloned().collect();

        ids.sort();

        ids
    }

    pub fn finish(&mut self, campaign_id: &str) -> bool {
        self.finished.insert(campaign_id.to_owned())
    }

    pub fn tell_unlinked(&mut self, drop_id: &str) -> bool {
        self.told_unlinked.insert(drop_id.to_owned())
    }

    pub fn forget_stale_told_unlinked(&mut self, campaigns: &HashMap<String, Campaign>) {
        self.told_unlinked.retain(|drop_id| {
            campaigns
                .values()
                .any(|c| c.drops.iter().any(|d| &d.id == drop_id))
        });
    }
}
