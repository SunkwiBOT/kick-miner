// ! Channel points predictions, shared by both apps: the bet settings, the
// prediction as each platform's client reads it, the choice of a side and a
// stake, and the prediction history with its export.

pub mod decision;
pub mod event;
pub mod history;
pub mod settings;
pub mod store;

pub use decision::{
    bet_time, decide, select_outcome, Decision, Pick, Skip, Verdict, MAX_PREDICTION_POINTS,
    MIN_PREDICTION_POINTS,
};
pub use event::{PredictionEvent, PredictionOutcome};
pub use history::{
    render, BetResult, ExportFormat, OutcomeRecord, OutcomeSnapshot, PredictionRecord,
};
pub use settings::{
    BetFilter, BetTiming, FilterBy, FilterOp, PredictionSettings, Strategy, BET_DELAY_SECONDS,
    BET_GAP_PERCENT, BET_MIN_BETTORS, BET_PERCENTAGE, BET_POINTS_MIN, BET_TIMING_PERCENT,
};
pub use store::{PredictionBet, PredictionExportFilter};
