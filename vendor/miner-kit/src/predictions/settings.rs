use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::decision::{MAX_PREDICTION_POINTS, MIN_PREDICTION_POINTS};

pub const BET_PERCENTAGE: RangeInclusive<u8> = 1..=100;

pub const BET_TIMING_PERCENT: RangeInclusive<u8> = 1..=99;

pub const BET_GAP_PERCENT: RangeInclusive<u8> = 0..=100;

pub const BET_MIN_BETTORS: RangeInclusive<u32> = 0..=100_000;

// ! A bet placed at the very close reaches the platform once betting has closed.
pub const BET_DELAY_SECONDS: RangeInclusive<u32> = 2..=300;

pub const BET_POINTS_MIN: u32 = 1;

// ! Odds of 1 give the stake back at best: no stake keeps them there.
pub const BET_MIN_ODDS: RangeInclusive<f64> = 1.01..=1_000.0;

pub const BET_LOSS_LIMIT_MIN: u32 = MIN_PREDICTION_POINTS as u32;
// ! What the switches put in their field.
pub const BET_LOSS_LIMIT_DEFAULT: u32 = 100_000;
pub const BET_MIN_ODDS_DEFAULT: f64 = 1.5;
// ! The first votes say little: a bet that waits for its conditions leaves them this long.
pub const BET_ELAPSED_SECONDS_DEFAULT: u32 = 60;

pub const BET_RULES_MAX: usize = 20;

pub const BET_RULE_STAKE: RangeInclusive<f64> = 0.1..=100.0;

pub const BET_RULE_CHANCE: RangeInclusive<u8> = 1..=99;

pub const BET_TITLE_MAX_LENGTH: usize = 100;

pub const BET_ELAPSED_SECONDS_MAX: u32 = 3_600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum Strategy {
    #[default]
    Smart,
    MostVoted,
    HighOdds,
    Percentage,
    SmartMoney,
    Number1,
    Number2,
    Number3,
    Number4,
    // ! The outcome with the title the user wrote, wherever it stands.
    OutcomeTitle,
    // ! The first line of the user's own table that fits.
    Rules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum RuleShare {
    AtMost,
    AtLeast,
}

// ! One line of the betting table: a side holding this share of the points gets this stake.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BetRuleType"))]
pub struct BetRule {
    pub when: RuleShare,
    pub share: f64,
    // ! A share of the balance, in percent, to a tenth.
    pub stake: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub max_points: Option<u32>,
    // ! How often the line bets when it fits, in percent: always without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub chance: Option<u8>,
}

impl BetRule {
    fn valid(&self) -> bool {
        let points = MIN_PREDICTION_POINTS..=MAX_PREDICTION_POINTS;
        let tenths = self.stake * 10.0;

        (0.0..=100.0).contains(&self.share)
            && BET_RULE_STAKE.contains(&self.stake)
            && (tenths - tenths.round()).abs() < 1e-6
            && self
                .max_points
                .is_none_or(|most| points.contains(&i64::from(most)))
            && self
                .chance
                .is_none_or(|chance| BET_RULE_CHANCE.contains(&chance))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum FilterBy {
    TotalUsers,
    TotalPoints,
    Odds,
    OddsPercentage,
    PercentageUsers,
    DecisionUsers,
    DecisionPoints,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum FilterOp {
    Gt,
    Lt,
    Gte,
    Lte,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BetFilterType"))]
pub struct BetFilter {
    pub by: FilterBy,
    pub op: FilterOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum BetTiming {
    AtOpen,
    #[default]
    BeforeClose,
    Percent,
    // ! As soon as every condition is met, from `min_elapsed_seconds` after the opening.
    WhenReady,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if"
)]
const fn is_on(enabled: &bool) -> bool {
    *enabled
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "PredictionSettingsType")
)]
pub struct PredictionSettings {
    pub enabled: bool,
    pub strategy: Strategy,
    pub percentage: u8,
    pub max_points: u32,
    pub min_points: u32,
    pub timing: BetTiming,
    pub delay_seconds: u32,
    pub timing_percent: u8,
    pub stealth: bool,
    pub percentage_gap: u8,
    pub min_bettors: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub filter: Option<BetFilter>,
    // ! The switch of the value above it: off, the value stays and nothing reads it
    // (`active_filter`). A value stored with no switch is on.
    #[serde(skip_serializing_if = "is_on")]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<bool>"))]
    pub filter_enabled: bool,
    // ! The odds the bet must still have once its own stake is in the pool (`active_min_odds`).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub min_odds: Option<f64>,
    #[serde(skip_serializing_if = "is_on")]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<bool>"))]
    pub min_odds_enabled: bool,
    // ! Betting stops on the channel once its bets have lost this much (`active_loss_limit`).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional = nullable))]
    pub loss_limit: Option<u32>,
    #[serde(skip_serializing_if = "is_on")]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<bool>"))]
    pub loss_limit_enabled: bool,
    // ! A write that does not name the limit keeps the channel's own, its switch too unless it says
    // it: only a `null` removes the limit.
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub loss_limit_unsaid: bool,
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub loss_limit_switch_unsaid: bool,
    pub min_elapsed_seconds: u32,
    pub outcome_title: String,
    // ! Only the predictions whose title holds this text, any of them when empty.
    pub title_filter: String,
    pub rules: Vec<BetRule>,
}

impl Default for PredictionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            strategy: Strategy::Smart,
            percentage: 5,
            max_points: 50_000,
            min_points: 10,
            timing: BetTiming::BeforeClose,
            delay_seconds: 6,
            timing_percent: 80,
            stealth: false,
            percentage_gap: 20,
            min_bettors: 20,
            filter: None,
            filter_enabled: true,
            min_odds: None,
            min_odds_enabled: true,
            loss_limit: None,
            loss_limit_enabled: true,
            loss_limit_unsaid: false,
            loss_limit_switch_unsaid: false,
            min_elapsed_seconds: BET_ELAPSED_SECONDS_DEFAULT,
            outcome_title: String::new(),
            title_filter: String::new(),
            rules: Vec::new(),
        }
    }
}

impl PredictionSettings {
    pub fn active_filter(&self) -> Option<&BetFilter> {
        self.filter.as_ref().filter(|_| self.filter_enabled)
    }

    pub fn active_min_odds(&self) -> Option<f64> {
        self.min_odds.filter(|_| self.min_odds_enabled)
    }

    pub fn active_loss_limit(&self) -> Option<u32> {
        self.loss_limit.filter(|_| self.loss_limit_enabled)
    }

    pub fn keep_unsaid_limit(&mut self, before: Option<&Self>) {
        let switch_unsaid = std::mem::take(&mut self.loss_limit_switch_unsaid);

        if std::mem::take(&mut self.loss_limit_unsaid) {
            self.loss_limit = before.and_then(|before| before.loss_limit);

            if switch_unsaid {
                self.loss_limit_enabled = before.is_none_or(|before| before.loss_limit_enabled);
            }
        }
    }

    // ! The first field out of its range, named as the API names it.
    pub fn invalid_field(&self) -> Option<&'static str> {
        let points = i64::from(BET_POINTS_MIN)..=MAX_PREDICTION_POINTS;

        [
            ("percentage", BET_PERCENTAGE.contains(&self.percentage)),
            (
                "timing_percent",
                BET_TIMING_PERCENT.contains(&self.timing_percent),
            ),
            (
                "percentage_gap",
                BET_GAP_PERCENT.contains(&self.percentage_gap),
            ),
            ("min_bettors", BET_MIN_BETTORS.contains(&self.min_bettors)),
            (
                "delay_seconds",
                BET_DELAY_SECONDS.contains(&self.delay_seconds),
            ),
            ("min_points", self.min_points >= BET_POINTS_MIN),
            ("max_points", points.contains(&i64::from(self.max_points))),
            (
                "filter.value",
                self.filter.is_none_or(|filter| filter.value.is_finite()),
            ),
            (
                "min_odds",
                self.min_odds
                    .is_none_or(|odds| BET_MIN_ODDS.contains(&odds)),
            ),
            (
                "loss_limit",
                self.loss_limit
                    .is_none_or(|limit| limit >= BET_LOSS_LIMIT_MIN),
            ),
            (
                "min_elapsed_seconds",
                self.min_elapsed_seconds <= BET_ELAPSED_SECONDS_MAX,
            ),
            (
                "outcome_title",
                self.outcome_title.chars().count() <= BET_TITLE_MAX_LENGTH,
            ),
            (
                "title_filter",
                self.title_filter.chars().count() <= BET_TITLE_MAX_LENGTH,
            ),
            (
                "rules",
                self.rules.len() <= BET_RULES_MAX && self.rules.iter().all(BetRule::valid),
            ),
        ]
        .into_iter()
        .find_map(|(field, valid)| (!valid).then_some(field))
    }
}
