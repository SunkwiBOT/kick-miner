use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::time::Instant;

// ! How often an account's pass runs, so how soon a read that failed is tried again.
pub const PASS: Duration = Duration::from_secs(20);
// ! A failure the next tries clear is for the logs alone. One still there by then lasts, and the user
// is told.
pub const LASTING_AFTER: Duration = Duration::from_secs(5 * 60);

// ! What an account keeps reading from its platform, that fails as one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountRead {
    Session,
    Inventory,
    Channels,
}

// ! A read that keeps failing, as the account shows it beside its problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "FailingReadType"))]
pub struct FailingRead {
    pub read: AccountRead,
    pub since: Timestamp,
    pub tried_at: Timestamp,
    pub next_try_at: Timestamp,
}

#[derive(Debug, Clone, Copy)]
struct Streak {
    failures: u32,
    began: Instant,
    since: Timestamp,
    tried_at: Timestamp,
    wait: Duration,
}

// ! A periodic read that failed is tried again at the next pass; each further failure in a row
// waits twice as long, never longer than the read's own interval.
#[derive(Debug)]
pub struct ReadRetry<C> {
    streak: Option<Streak>,
    at: Option<Instant>,
    problem: Option<C>,
    answered: bool,
}

impl<C> Default for ReadRetry<C> {
    fn default() -> Self {
        Self {
            streak: None,
            at: None,
            problem: None,
            answered: false,
        }
    }
}

impl<C: Copy> ReadRetry<C> {
    pub fn due(&self, now: Instant) -> bool {
        self.at.is_none_or(|at| at <= now)
    }

    pub fn problem(&self) -> Option<C> {
        self.problem
    }

    // ! `problem`: none for a failure told by something else (a refused session, by the sign-in).
    pub fn failed(&mut self, now: Instant, interval: Duration, problem: Option<C>) {
        let clock = Timestamp::now();
        let (failures, began, since) = self.streak.map_or((1, now, clock), |streak| {
            (
                streak.failures.saturating_add(1),
                streak.began,
                streak.since,
            )
        });
        let wait = match failures {
            1 => Duration::ZERO,
            n => PASS.saturating_mul(1 << (n - 1).min(8)),
        }
        .min(interval);

        self.problem = problem;
        self.at = Some(now + wait);
        self.streak = Some(Streak {
            failures,
            began,
            since,
            tried_at: clock,
            wait,
        });
    }

    // ! How long it had been failing for, when that was long enough to be told.
    pub fn succeeded(&mut self, now: Instant) -> Option<Duration> {
        let lasted = self
            .streak
            .filter(|_| self.lasts(now))
            .map(|streak| now.duration_since(streak.began));

        *self = Self {
            answered: true,
            ..Self::default()
        };

        lasted
    }

    // ! The read is not asked for any more: what it was failing at says nothing now.
    pub fn forget(&mut self) {
        *self = Self {
            answered: self.answered,
            ..Self::default()
        };
    }

    // ! An account that never read anything has nothing else to show: its second failure in a row
    // is told.
    pub fn lasts(&self, now: Instant) -> bool {
        self.streak.is_some_and(|streak| {
            streak.failures > 1
                && (!self.answered || now.duration_since(streak.began) >= LASTING_AFTER)
        })
    }

    // ! No problem beside it: the platform keeps refusing the read as it would an ended session.
    pub fn lasting(&self, read: AccountRead, now: Instant) -> Option<(Option<C>, FailingRead)> {
        let streak = self.streak.filter(|_| self.lasts(now))?;

        Some((
            self.problem,
            FailingRead {
                read,
                since: streak.since,
                tried_at: streak.tried_at,
                next_try_at: streak.tried_at + streak.wait.max(PASS),
            },
        ))
    }
}
