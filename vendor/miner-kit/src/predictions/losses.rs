// ! What the channel's own bets have lost, wins taken off, and the stop once the user's limit is
// reached: only the user lifts it. Watching lifts a balance, never this count.

use std::collections::HashMap;

use jiff::Timestamp;
use rusqlite::{params, Connection};

use super::decision::MIN_PREDICTION_POINTS;
use crate::sql::{Database, DatabaseError};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChannelLoss {
    // ! Its name when last seen: the count follows the channel's id through a rename.
    pub channel: String,
    pub lost: i64,
    pub stopped_at: Option<Timestamp>,
}

impl ChannelLoss {
    // ! True when this bet is the one that reaches the limit.
    pub fn settle(&mut self, stake: i64, payout: i64, limit: u32, now: Timestamp) -> bool {
        self.lost = (self.lost + stake - payout).max(0);

        if self.stopped_at.is_some() || !self.reaches(limit) {
            return false;
        }

        self.stopped_at = Some(now);

        true
    }

    // ! Nothing the platform takes as a bet is left before the limit.
    pub fn reaches(&self, limit: u32) -> bool {
        i64::from(limit) - self.lost < MIN_PREDICTION_POINTS
    }
}

pub fn load(
    database: &impl Database,
    account_id: &str,
) -> Result<HashMap<String, ChannelLoss>, DatabaseError> {
    let connection = database.connection();
    let mut statement = connection.prepare_cached(
        "SELECT channel_id, channel, lost, stopped_at FROM prediction_loss WHERE account_id = ?1",
    )?;
    let losses = statement
        .query_map([account_id], |row| {
            Ok((
                row.get(0)?,
                ChannelLoss {
                    channel: row.get(1)?,
                    lost: row.get(2)?,
                    stopped_at: row
                        .get::<_, Option<i64>>(3)?
                        .and_then(|at| Timestamp::from_millisecond(at).ok()),
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;

    Ok(losses)
}

pub fn save(
    connection: &Connection,
    account_id: &str,
    channel_id: &str,
    loss: &ChannelLoss,
) -> Result<(), DatabaseError> {
    connection.execute(
        "INSERT INTO prediction_loss(account_id, channel_id, channel, lost, stopped_at)
         SELECT ?1, ?2, ?3, ?4, ?5 WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)
         ON CONFLICT(account_id, channel_id) DO UPDATE SET
             channel = excluded.channel, lost = excluded.lost, stopped_at = excluded.stopped_at",
        params![
            account_id,
            channel_id,
            loss.channel,
            loss.lost,
            loss.stopped_at.map(|at| at.as_millisecond()),
        ],
    )?;

    Ok(())
}

pub fn clear(
    database: &impl Database,
    account_id: &str,
    channel_id: &str,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "DELETE FROM prediction_loss WHERE account_id = ?1 AND channel_id = ?2",
        params![account_id, channel_id],
    )?;

    Ok(())
}
