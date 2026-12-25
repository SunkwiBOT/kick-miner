// ! The bets the app's accounts place on one prediction, together: each lowers the odds the others
// were promised, long before the platform's own numbers tell it.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use tokio::time::Instant;

use super::decision::Verdict;

// ! A bet the numbers may not hold yet is counted twice rather than not at all.
const TOLD_AFTER: Duration = Duration::from_secs(5);

const KEPT_FOR: Duration = Duration::from_secs(2 * 60 * 60);

struct OwnBet {
    account_id: String,
    outcome_id: String,
    points: i64,
    placed_at: Instant,
}

#[derive(Default)]
pub struct OwnBets(Mutex<HashMap<String, Vec<OwnBet>>>);

pub fn shared() -> Arc<OwnBets> {
    static SHARED: LazyLock<Arc<OwnBets>> = LazyLock::new(Arc::default);

    SHARED.clone()
}

impl OwnBets {
    // ! One account decides at a time: a bet it takes is there before the next one reads the odds.
    // `seen_at`: when the numbers it decides on were read.
    pub fn deciding(
        &self,
        event_id: &str,
        account_id: &str,
        seen_at: Instant,
        decide: impl FnOnce(&[(&str, i64)]) -> Verdict,
    ) -> Verdict {
        let mut bets = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let now = Instant::now();

        bets.retain(|_, placed| {
            placed
                .last()
                .is_some_and(|bet| now.duration_since(bet.placed_at) < KEPT_FOR)
        });

        let placed = bets.entry(event_id.to_owned()).or_default();
        let beside: Vec<(&str, i64)> = placed
            .iter()
            .filter(|bet| bet.placed_at + TOLD_AFTER > seen_at)
            .map(|bet| (bet.outcome_id.as_str(), bet.points))
            .collect();
        let verdict = decide(&beside);

        if let Verdict::Bet(decision) = &verdict {
            placed.push(OwnBet {
                account_id: account_id.to_owned(),
                outcome_id: decision.outcome_id.clone(),
                points: decision.points,
                placed_at: now,
            });
        }

        verdict
    }

    pub fn refused(&self, event_id: &str, account_id: &str) {
        let mut bets = self.0.lock().unwrap_or_else(|error| error.into_inner());

        if let Some(placed) = bets.get_mut(event_id) {
            placed.retain(|bet| bet.account_id != account_id);
        }
    }
}
