use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::decision::MAX_PREDICTION_POINTS;

pub const BET_PERCENTAGE: RangeInclusive<u8> = 1..=100;

pub const BET_TIMING_PERCENT: RangeInclusive<u8> = 1..=99;

pub const BET_GAP_PERCENT: RangeInclusive<u8> = 0..=100;

pub const BET_MIN_BETTORS: RangeInclusive<u32> = 0..=100_000;

// ! A bet placed at the very close reaches the platform once betting has closed.
pub const BET_DELAY_SECONDS: RangeInclusive<u32> = 2..=300;

pub const BET_POINTS_MIN: u32 = 1;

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
        }
    }
}

impl PredictionSettings {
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
        ]
        .into_iter()
        .find_map(|(field, valid)| (!valid).then_some(field))
    }
}
