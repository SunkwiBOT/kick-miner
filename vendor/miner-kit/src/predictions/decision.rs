use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use super::event::{PredictionEvent, PredictionOutcome};
use super::history::{DecisionCheck, DecisionCheckKind};
use super::settings::{
    BetFilter, BetRule, BetTiming, FilterBy, FilterOp, PredictionSettings, RuleShare, Strategy,
    BET_TIMING_PERCENT,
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
        BetTiming::WhenReady => event
            .created_at
            .checked_add(SignedDuration::from_secs(i64::from(
                settings.min_elapsed_seconds,
            )))
            .unwrap_or(event.created_at),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pick {
    Strategy,
    PointsMajority { share: f64 },
    BestOdds { odds: f64, gap: u8 },
    // ! The table's line, counted from 1, and the side's share of the points.
    Rule { line: usize, share: f64 },
}

impl Pick {
    pub fn reason(&self) -> Option<String> {
        match self {
            Self::Strategy => None,
            Self::PointsMajority { share } => Some(format!("{share:.0}% of the points")),
            Self::BestOdds { odds, gap } => {
                Some(format!("best odds {odds:.2} (sides within {gap}%)"))
            }
            Self::Rule { line, share } => Some(format!("rule {line}, {share:.1}% of the points")),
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
    // ! The prediction's title does not hold the text asked for.
    TitleFiltered,
    // ! No side has the title the user wrote.
    OutcomeNotFound,
    // ! No line of the table fits.
    NoRule,
    // ! The line that fits was not drawn this time.
    RuleNotDrawn,
    // ! No stake the platform takes keeps the odds asked for.
    OddsTooLow,
    // ! The channel's bets have lost as much as the user allows, or the ones still open may.
    LossLimit,
    // ! The channel has a limit whose count cannot be read or written.
    LossCountUnread,
    // ! Nobody is on another side: winning would give the stake back.
    NothingToWin,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Bet(Decision),
    TooFewBettors { bettors: i64, minimum: u32 },
    Pass(Skip),
}

impl Verdict {
    // ! Nothing the prediction may still become brings a bet: the bettors are counted once, at the
    // bet time, unless the bet waits for its conditions.
    pub fn is_final(&self, settings: &PredictionSettings) -> bool {
        match self {
            Self::Bet(_) | Self::Pass(Skip::PredictionsOff) => true,
            Self::TooFewBettors { .. } => {
                settings.strategy == Strategy::Smart && settings.timing != BetTiming::WhenReady
            }
            Self::Pass(_) => false,
        }
    }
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
        Strategy::OutcomeTitle => outcomes
            .iter()
            .position(|o| same_title(&o.title, &settings.outcome_title)),
        Strategy::Rules => {
            return select_rule(outcomes, &settings.rules)
                .map(|(index, line, share)| (index, Pick::Rule { line, share }))
        }
    };

    index.map(|index| (index, Pick::Strategy))
}

fn folded(title: &str) -> String {
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

// ! The whole title, whatever its case and its spaces: a part of it would take « Win » for « No win ».
fn same_title(title: &str, wanted: &str) -> bool {
    let wanted = folded(wanted);

    !wanted.is_empty() && folded(title) == wanted
}

fn title_allowed(title: &str, filter: &str) -> bool {
    let filter = folded(filter);

    filter.is_empty() || folded(title).contains(&filter)
}

// ! The side, the line counted from 1 and that side's share. « At most » reads the side with the
// fewest points among those somebody backs, « at least » the one with the most.
fn select_rule(outcomes: &[PredictionOutcome], rules: &[BetRule]) -> Option<(usize, usize, f64)> {
    let (fewest, _) = outcomes
        .iter()
        .enumerate()
        .filter(|(_, outcome)| outcome.total_points > 0)
        .min_by_key(|(_, outcome)| outcome.total_points)?;
    let most = max_by_i64(outcomes, |o| o.total_points)?;

    rules.iter().enumerate().find_map(|(line, rule)| {
        let (side, fits) = match rule.when {
            RuleShare::AtMost => (fewest, outcomes[fewest].odds_percentage <= rule.share),
            RuleShare::AtLeast => (most, outcomes[most].odds_percentage >= rule.share),
        };

        fits.then(|| (side, line + 1, outcomes[side].odds_percentage))
    })
}

// ! Drawn from the prediction itself, so neither another look nor another line draws again (FNV-1a).
fn drawn(event_id: &str, chance: u8) -> bool {
    let hash = event_id
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });

    (hash ^ (hash >> 32)) % 100 < u64::from(chance)
}

// ! The odds of a side once `stake` more points are on it.
pub fn odds_after(event: &PredictionEvent, index: usize, stake: i64) -> f64 {
    let pool: i64 = event.outcomes.iter().map(|o| o.total_points).sum();
    let side = event.outcomes[index].total_points + stake;

    if side > 0 {
        (pool + stake) as f64 / side as f64
    } else {
        0.0
    }
}

// ! The points of the prediction and of a side, those the numbers do not tell yet with them.
fn pool_and_side(event: &PredictionEvent, index: usize, own: &[(&str, i64)]) -> (i64, i64) {
    let mut pool: i64 = event.outcomes.iter().map(|o| o.total_points).sum();
    let mut side = event.outcomes[index].total_points;

    for (outcome, points) in own {
        pool += points;

        if *outcome == event.outcomes[index].id {
            side += points;
        }
    }

    (pool, side)
}

// ! The most points that leave the side at `odds`: (pool - odds * side) / (odds - 1).
fn most_for_odds(event: &PredictionEvent, index: usize, odds: f64, own: &[(&str, i64)]) -> i64 {
    let (pool, side) = pool_and_side(event, index, own);
    let most = ((pool as f64 - odds * side as f64) / (odds - 1.0)).floor() as i64;

    if most > 0 && ((pool + most) as f64 / (side + most) as f64) < odds {
        most - 1
    } else {
        most
    }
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

fn filter_value(filter: &BetFilter, event: &PredictionEvent, chosen: &PredictionOutcome) -> f64 {
    match filter.by {
        FilterBy::TotalUsers => event.outcomes.iter().map(|o| o.total_users).sum::<i64>() as f64,
        FilterBy::TotalPoints => event.outcomes.iter().map(|o| o.total_points).sum::<i64>() as f64,
        FilterBy::Odds => chosen.odds,
        FilterBy::OddsPercentage => chosen.odds_percentage,
        FilterBy::PercentageUsers => chosen.percentage_users,
        FilterBy::DecisionUsers => chosen.total_users as f64,
        FilterBy::DecisionPoints => chosen.total_points as f64,
    }
}

fn passes_filter(filter: &BetFilter, event: &PredictionEvent, chosen: &PredictionOutcome) -> bool {
    let value = filter_value(filter, event, chosen);

    match filter.op {
        FilterOp::Gt => value > filter.value,
        FilterOp::Lt => value < filter.value,
        FilterOp::Gte => value >= filter.value,
        FilterOp::Lte => value <= filter.value,
    }
}

// ! Read before the first bettors, a share says nothing: these two wait for some.
fn needs_bettors(strategy: Strategy) -> bool {
    matches!(strategy, Strategy::Smart | Strategy::Rules)
}

// ! What the prediction and the settings do not say of a bet.
#[derive(Debug, Clone, Copy, Default)]
pub struct Around<'a> {
    // ! The most this bet may lose, when a limit leaves less than the settings would stake.
    pub room: Option<i64>,
    // ! By outcome, what the app's other accounts staked that the numbers do not tell yet.
    pub own: &'a [(&'a str, i64)],
}

pub fn decide(
    event: &PredictionEvent,
    settings: &PredictionSettings,
    balance: i64,
    around: Around<'_>,
) -> Verdict {
    if !settings.enabled {
        return Verdict::Pass(Skip::PredictionsOff);
    }

    if balance <= 0 || balance <= i64::from(settings.min_points) {
        return Verdict::Pass(Skip::NotEnoughPoints);
    }

    if !title_allowed(&event.title, &settings.title_filter) {
        return Verdict::Pass(Skip::TitleFiltered);
    }

    if needs_bettors(settings.strategy) {
        let bettors: i64 = event.outcomes.iter().map(|o| o.total_users).sum();

        if bettors < i64::from(settings.min_bettors) {
            return Verdict::TooFewBettors {
                bettors,
                minimum: settings.min_bettors,
            };
        }
    }

    let Some((index, pick)) = select_outcome(&event.outcomes, settings) else {
        return Verdict::Pass(match settings.strategy {
            Strategy::OutcomeTitle => Skip::OutcomeNotFound,
            Strategy::Rules => Skip::NoRule,
            _ => Skip::NoOutcome,
        });
    };
    let chosen = &event.outcomes[index];

    if let Some(filter) = settings.active_filter() {
        if !passes_filter(filter, event, chosen) {
            return Verdict::Pass(Skip::Filtered);
        }
    }

    let mut points = match pick {
        Pick::Rule { line, .. } => {
            let rule = &settings.rules[line - 1];

            if rule.chance.is_some_and(|chance| !drawn(&event.id, chance)) {
                return Verdict::Pass(Skip::RuleNotDrawn);
            }

            let tenths = (rule.stake * 10.0).round() as i64;

            (balance * tenths / 1_000).min(rule.max_points.map_or(i64::MAX, i64::from))
        }
        _ => balance * i64::from(settings.percentage.clamp(1, 100)) / 100,
    };

    points = points
        .min(i64::from(settings.max_points))
        .min(MAX_PREDICTION_POINTS)
        .min(balance)
        .min(around.room.unwrap_or(i64::MAX));

    if settings.stealth && chosen.top_points > 0 && points >= chosen.top_points {
        let offset = 1 + (rand::random::<u8>() % 5) as i64;
        points = (chosen.top_points - offset).max(0);
    }

    if let Some(odds) = settings.active_min_odds() {
        let most = most_for_odds(event, index, odds, around.own);

        if most < MIN_PREDICTION_POINTS {
            return Verdict::Pass(Skip::OddsTooLow);
        }

        points = points.min(most);
    }

    if points < MIN_PREDICTION_POINTS {
        return Verdict::Pass(Skip::StakeTooSmall);
    }

    // ! « As soon as voting opens » bets before anybody else, on purpose.
    let first_in = settings.timing == BetTiming::AtOpen && settings.strategy != Strategy::Rules;

    let opposite = event
        .outcomes
        .iter()
        .any(|outcome| outcome.id != chosen.id && outcome.total_points > 0);

    if !first_in && !opposite {
        return Verdict::Pass(Skip::NothingToWin);
    }

    Verdict::Bet(Decision {
        outcome_id: chosen.id.clone(),
        outcome_index: index,
        points,
        pick,
    })
}

// ! What `decide` compared, for the detailed history.
pub fn checks(
    event: &PredictionEvent,
    settings: &PredictionSettings,
    balance: i64,
    around: Around<'_>,
) -> Vec<DecisionCheck> {
    let mut checks = vec![DecisionCheck {
        check: DecisionCheckKind::Balance,
        value: balance as f64,
        wanted: f64::from(settings.min_points),
        passed: balance > i64::from(settings.min_points),
    }];

    if needs_bettors(settings.strategy) {
        let bettors: i64 = event.outcomes.iter().map(|o| o.total_users).sum();

        checks.push(DecisionCheck {
            check: DecisionCheckKind::Bettors,
            value: bettors as f64,
            wanted: f64::from(settings.min_bettors),
            passed: bettors >= i64::from(settings.min_bettors),
        });
    }

    let Some((index, _)) = select_outcome(&event.outcomes, settings) else {
        return checks;
    };
    let chosen = &event.outcomes[index];

    if let Some(filter) = settings.active_filter() {
        checks.push(DecisionCheck {
            check: DecisionCheckKind::Filter,
            value: filter_value(filter, event, chosen),
            wanted: filter.value,
            passed: passes_filter(filter, event, chosen),
        });
    }

    if let Some(odds) = settings.active_min_odds() {
        let (pool, side) = pool_and_side(event, index, around.own);
        let value = (pool + MIN_PREDICTION_POINTS) as f64 / (side + MIN_PREDICTION_POINTS) as f64;

        checks.push(DecisionCheck {
            check: DecisionCheckKind::OddsAfterBet,
            value,
            wanted: odds,
            passed: value >= odds,
        });
    }

    checks
}
