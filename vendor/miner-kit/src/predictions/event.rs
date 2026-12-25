use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

// ! A prediction's `status`, as each platform's client writes it.
pub const ACTIVE: &str = "ACTIVE";
pub const LOCKED: &str = "LOCKED";
pub const RESOLVED: &str = "RESOLVED";
pub const CANCELED: &str = "CANCELED";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PredictionOutcome {
    pub id: String,
    pub title: String,
    // ! The platform's colour for the side, empty where it shows none.
    #[serde(default)]
    pub color: String,
    pub total_users: i64,
    pub total_points: i64,
    pub top_points: i64,
    #[serde(default)]
    pub percentage_users: f64,
    #[serde(default)]
    pub odds: f64,
    #[serde(default)]
    pub odds_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PredictionEvent {
    pub id: String,
    pub channel_id: String,
    pub title: String,
    pub status: String,
    pub created_at: Timestamp,
    pub window_seconds: i64,
    pub outcomes: Vec<PredictionOutcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winning_outcome_id: Option<String>,
}

impl PredictionEvent {
    pub fn update_outcomes(&mut self) {
        let total_users: i64 = self.outcomes.iter().map(|o| o.total_users).sum();
        let total_points: i64 = self.outcomes.iter().map(|o| o.total_points).sum();

        for outcome in &mut self.outcomes {
            outcome.percentage_users = if total_users > 0 {
                outcome.total_users as f64 * 100.0 / total_users as f64
            } else {
                0.0
            };

            outcome.odds = if outcome.total_points > 0 {
                total_points as f64 / outcome.total_points as f64
            } else {
                0.0
            };

            outcome.odds_percentage = if total_points > 0 {
                outcome.total_points as f64 * 100.0 / total_points as f64
            } else {
                0.0
            };
        }
    }

    pub fn closes_at(&self) -> Timestamp {
        self.created_at
            .checked_add(SignedDuration::from_secs(self.window_seconds))
            .unwrap_or(self.created_at)
    }

    // ! Resolved without its winner told, nothing says yet what a bet on it became.
    pub fn ended(&self) -> bool {
        match self.status.as_str() {
            CANCELED => true,
            RESOLVED => self.winning_outcome_id.is_some(),
            _ => false,
        }
    }
}
