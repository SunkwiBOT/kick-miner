use jiff::Timestamp;
use miner_kit::predictions::store::{self as history, PredictionBet, PredictionExportFilter};
use miner_kit::predictions::{BetResult, PredictionEvent, PredictionRecord, Skip};

use super::Store;
use crate::error::Result;

impl Store {
    pub fn record_prediction(
        &self,
        account_id: &str,
        channel: &str,
        event: &PredictionEvent,
        now: Timestamp,
    ) -> Result<()> {
        Ok(history::record(self, account_id, channel, event, now)?)
    }

    pub fn record_prediction_bet_time(
        &self,
        account_id: &str,
        event: &PredictionEvent,
        now: Timestamp,
    ) -> Result<()> {
        Ok(history::record_bet_time(self, account_id, event, now)?)
    }

    pub fn record_prediction_bet(
        &self,
        account_id: &str,
        event_id: &str,
        bet: &PredictionBet,
    ) -> Result<()> {
        Ok(history::record_bet(self, account_id, event_id, bet)?)
    }

    pub fn record_prediction_skip(
        &self,
        account_id: &str,
        event_id: &str,
        skip: Skip,
    ) -> Result<()> {
        Ok(history::record_skip(self, account_id, event_id, skip)?)
    }

    pub fn record_prediction_made(
        &self,
        account_id: &str,
        event_id: &str,
        outcome_id: &str,
        points: i64,
    ) -> Result<()> {
        Ok(history::record_made(
            self, account_id, event_id, outcome_id, points,
        )?)
    }

    pub fn record_prediction_result(
        &self,
        account_id: &str,
        event_id: &str,
        result: BetResult,
        payout: i64,
    ) -> Result<()> {
        Ok(history::record_result(
            self, account_id, event_id, result, payout,
        )?)
    }

    pub fn predictions(
        &self,
        filter: &PredictionExportFilter,
        limit: usize,
    ) -> Result<Vec<PredictionRecord>> {
        Ok(history::read(self, filter, limit)?)
    }

    pub fn prune_predictions(&self, cutoff: Timestamp) -> Result<usize> {
        self.delete_in_batches(history::PRUNE_SQL, &cutoff.as_millisecond())
    }
}
