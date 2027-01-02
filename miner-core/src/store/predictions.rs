use jiff::Timestamp;
use miner_kit::predictions::bets::{self, LetGo};
use miner_kit::predictions::journal::{self, JournalPredictionCursor, JournalPredictionsPage};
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

    // ! Told by the strategy that let it go, whatever the prediction history keeps.
    pub fn record_no_bet(
        &self,
        account_id: &str,
        let_go: &LetGo<'_>,
        now: Timestamp,
    ) -> Result<()> {
        Ok(bets::write_no_bet(&self.lock(), account_id, let_go, now)?)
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

    pub fn journal_predictions(
        &self,
        account_ids: Option<&[String]>,
        before: Option<JournalPredictionCursor>,
        limit: usize,
    ) -> Result<JournalPredictionsPage> {
        Ok(journal::page(
            self,
            account_ids,
            before,
            limit,
            Timestamp::now(),
        )?)
    }

    // ! `own`: the accounts that keep their predictions for a time of their own, `None` for ever.
    pub fn prune_predictions(
        &self,
        cutoff: Option<Timestamp>,
        own: &[(String, Option<Timestamp>)],
    ) -> Result<usize> {
        let mut deleted = 0;

        for (account_id, cutoff) in own {
            if let Some(cutoff) = cutoff {
                deleted += self.delete_in_batches(
                    history::PRUNE_ACCOUNT_SQL,
                    &cutoff.as_millisecond(),
                    &[account_id],
                )?;
            }
        }

        if let Some(cutoff) = cutoff {
            let kept: Vec<&str> = own.iter().map(|(id, _)| id.as_str()).collect();
            let kept = serde_json::Value::from(kept).to_string();

            deleted +=
                self.delete_in_batches(history::PRUNE_SQL, &cutoff.as_millisecond(), &[&kept])?;
            deleted +=
                self.delete_in_batches(bets::PRUNE_UNBET_SQL, &cutoff.as_millisecond(), &[])?;
        }

        Ok(deleted)
    }
}
