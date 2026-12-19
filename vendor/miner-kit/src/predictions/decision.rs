use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use super::event::{PredictionEvent, PredictionOutcome};
use super::settings::{
    BetFilter, BetTiming, FilterBy, FilterOp, PredictionSettings, Strategy, BET_TIMING_PERCENT,
};

// ! Both platforms take a bet of 10 to 250,000 points, as their own vote forms do.
pub const MAX_PREDICTION_POINTS: i64 = 250_000;
pub const MIN_PREDICTION_POINTS: i64 = 10;

pub fn bet_time(event: &PredictionEvent, settings: &PredictionSettings) -> Timestamp {
    match settings.timing {
        BetTiming::AtOpen => event.created_at,
        BetTiming::BeforeClose => event
            .closes_at()
            .checked_sub(SignedDuration::from_secs(i64::from(settings.delay_seconds)))
            .unwrap_or(event.created_at),
        BetTiming::Percent => {
            let percent = i64::from(
                settings
                    .timing_percent
                    .clamp(*BET_TIMING_PERCENT.start(), *BET_TIMING_PERCENT.end()),
            );

            let share = event.window_seconds.saturating_mul(10 * percent);

            SignedDuration::try_from_millis_i128(i128::from(share))
                .and_then(|share| event.created_at.checked_add(share).ok())
                .unwrap_or_else(|| event.closes_at())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pick {
    Strategy,
    PointsMajority { share: f64 },
    BestOdds { odds: f64, gap: u8 },
}

impl Pick {
    pub fn reason(&self) -> Option<String> {
        match self {
            Self::Strategy => None,
            Self::PointsMajority { share } => Some(format!("{share:.0}% of the points")),
            Self::BestOdds { odds, gap } => {
                Some(format!("best odds {odds:.2} (sides within {gap}%)"))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decision {
    pub outcome_id: String,
    pub outcome_index: usize,
    pub points: i64,
    pub pick: Pick,
}

// ! Why a prediction got no bet, as kept in the prediction history and its
// export and told in the journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "PredictionSkip", repr(enum = name))
)]
pub enum Skip {
    PredictionsOff,
    // ! The account or the channel paused at the bet time.
    Paused,
    NotEnoughPoints,
    TooFewBettors,
    NoOutcome,
    Filtered,
    StakeTooSmall,
    ClosedBeforeBetTime,
    BetRefused,
    BetFailed,
    // ! The channel points side of an exclusion covers this live: its
    // category, a whole word of its title, or a campaign it streams kept out
    // there. The same exclusion that would leave the channel unwatched for
    // points leaves its predictions unbet too.
    Excluded,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Bet(Decision),
    TooFewBettors { bettors: i64, minimum: u32 },
    Pass(Skip),
}

fn max_by_f64(
    outcomes: &[PredictionOutcome],
    score: impl Fn(&PredictionOutcome) -> f64,
) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;

    for (index, outcome) in outcomes.iter().enumerate() {
        let value = score(outcome);

        if best.is_none_or(|(_, b)| value > b) {
            best = Some((index, value));
        }
    }

    best.map(|(index, _)| index)
}

fn max_by_i64(
    outcomes: &[PredictionOutcome],
    key: impl Fn(&PredictionOutcome) -> i64,
) -> Option<usize> {
    let mut best: Option<(usize, i64)> = None;

    for (index, outcome) in outcomes.iter().enumerate() {
        let value = key(outcome);

        if best.is_none_or(|(_, b)| value > b) {
            best = Some((index, value));
        }
    }

    best.map(|(index, _)| index)
}

pub fn select_outcome(
    outcomes: &[PredictionOutcome],
    settings: &PredictionSettings,
) -> Option<(usize, Pick)> {
    if outcomes.is_empty() {
        return None;
    }

    let numbered = |index: usize| {
        if index < outcomes.len() {
            Some(index)
        } else {
            max_by_f64(outcomes, |o| o.odds)
        }
    };

    let index = match settings.strategy {
        Strategy::MostVoted => max_by_i64(outcomes, |o| o.total_users),
        Strategy::HighOdds => max_by_f64(outcomes, |o| o.odds),
        Strategy::Percentage => max_by_f64(outcomes, |o| o.odds_percentage),
        Strategy::SmartMoney => max_by_i64(outcomes, |o| o.top_points),
        Strategy::Number1 => numbered(0),
        Strategy::Number2 => numbered(1),
        Strategy::Number3 => numbered(2),
        Strategy::Number4 => numbered(3),
        Strategy::Smart => return select_smart(outcomes, settings.percentage_gap),
    };

    index.map(|index| (index, Pick::Strategy))
}

// ! Both platforms show each side's share of the points, not of the people, so Smart
// follows the points.
fn select_smart(outcomes: &[PredictionOutcome], gap: u8) -> Option<(usize, Pick)> {
    let majority = max_by_i64(outcomes, |o| o.total_points)?;
    let share = outcomes[majority].odds_percentage;
    let runner_up = outcomes
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != majority)
        .map(|(_, o)| o.odds_percentage)
        .reduce(f64::max);

    if runner_up.is_some_and(|runner_up| share - runner_up < f64::from(gap)) {
        let best = max_by_f64(outcomes, |o| o.odds)?;

        return Some((
            best,
            Pick::BestOdds {
                odds: outcomes[best].odds,
                gap,
            },
        ));
    }

    Some((majority, Pick::PointsMajority { share }))
}

fn passes_filter(filter: &BetFilter, event: &PredictionEvent, chosen: &PredictionOutcome) -> bool {
    let value = match filter.by {
        FilterBy::TotalUsers => event.outcomes.iter().map(|o| o.total_users).sum::<i64>() as f64,
        FilterBy::TotalPoints => event.outcomes.iter().map(|o| o.total_points).sum::<i64>() as f64,
        FilterBy::Odds => chosen.odds,
        FilterBy::OddsPercentage => chosen.odds_percentage,
        FilterBy::PercentageUsers => chosen.percentage_users,
        FilterBy::DecisionUsers => chosen.total_users as f64,
        FilterBy::DecisionPoints => chosen.total_points as f64,
    };

    match filter.op {
        FilterOp::Gt => value > filter.value,
        FilterOp::Lt => value < filter.value,
        FilterOp::Gte => value >= filter.value,
        FilterOp::Lte => value <= filter.value,
    }
}

pub fn decide(event: &PredictionEvent, settings: &PredictionSettings, balance: i64) -> Verdict {
    if !settings.enabled {
        return Verdict::Pass(Skip::PredictionsOff);
    }

    if balance <= 0 || balance <= i64::from(settings.min_points) {
        return Verdict::Pass(Skip::NotEnoughPoints);
    }

    if settings.strategy == Strategy::Smart {
        let bettors: i64 = event.outcomes.iter().map(|o| o.total_users).sum();

        if bettors < i64::from(settings.min_bettors) {
            return Verdict::TooFewBettors {
                bettors,
                minimum: settings.min_bettors,
            };
        }
    }

    let Some((index, pick)) = select_outcome(&event.outcomes, settings) else {
        return Verdict::Pass(Skip::NoOutcome);
    };
    let chosen = &event.outcomes[index];

    if let Some(filter) = &settings.filter {
        if !passes_filter(filter, event, chosen) {
            return Verdict::Pass(Skip::Filtered);
        }
    }

    let mut points = balance * i64::from(settings.percentage.clamp(1, 100)) / 100;

    points = points
        .min(i64::from(settings.max_points))
        .min(MAX_PREDICTION_POINTS)
        .min(balance);

    if settings.stealth && chosen.top_points > 0 && points >= chosen.top_points {
        let offset = 1 + (rand::random::<u8>() % 5) as i64;
        points = (chosen.top_points - offset).max(0);
    }

    if points < MIN_PREDICTION_POINTS {
        return Verdict::Pass(Skip::StakeTooSmall);
    }

    Verdict::Bet(Decision {
        outcome_id: chosen.id.clone(),
        outcome_index: index,
        points,
        pick,
    })
}
