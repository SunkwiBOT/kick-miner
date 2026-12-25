// ! The recorded predictions as the Journal tells them: one line each once ended, for those the
// account did not bet on (a bet has its own events). Read beside the app's `history` table, each
// source with its own order and cursor.

use jiff::Timestamp;
use rusqlite::params_from_iter;
use serde::{Deserialize, Serialize};

use super::decision::Skip;
use super::event::{CANCELED, RESOLVED};
use crate::sql::{unreadable, AccountIds, Database, DatabaseError};

pub const SCHEMA: &str = "
CREATE INDEX IF NOT EXISTS prediction_journal ON prediction(ended_at)
    WHERE ended_at IS NOT NULL AND stake IS NULL;
";

// ! The platform stamps a prediction and this machine its « no bet » line: the two clocks may
// differ. The line names its prediction, or, written by an older version, its title alone.
const CLOCK_SLACK_MS: i64 = 5 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "JournalPredictionOutcomeType")
)]
pub struct JournalPredictionOutcome {
    pub title: String,
    pub points: i64,
    pub users: i64,
    pub winner: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "JournalPredictionType")
)]
pub struct JournalPrediction {
    pub id: String,
    // ! Its place among those ended at the same moment, as the cursor counts it: an account's twin on
    // the same channel ends with it.
    pub row: i64,
    pub account_id: String,
    pub account_login: String,
    pub channel: String,
    pub title: String,
    pub created_at: Timestamp,
    pub ended_at: Timestamp,
    pub canceled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub skip: Option<Skip>,
    #[serde(flatten)]
    pub skip_numbers: SkipNumbers,
    pub outcomes: Vec<JournalPredictionOutcome>,
}

// ! What the « no bet » line gave as its reason's numbers, under the names it has there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SkipNumbers {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub balance: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub required: Option<i64>,
}

// ! The last prediction of a page: the next one starts right after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "JournalPredictionCursorType")
)]
pub struct JournalPredictionCursor {
    pub before_at: Timestamp,
    pub before_row: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "HistoryPredictionsResponseType")
)]
pub struct JournalPredictionsPage {
    pub predictions: Vec<JournalPrediction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub next: Option<JournalPredictionCursor>,
}

struct Row {
    row: i64,
    id: String,
    account_id: String,
    account_login: String,
    channel: String,
    title: String,
    created_at: i64,
    ended_at: i64,
    canceled: bool,
    skip: Option<String>,
    winner: Option<String>,
    told: Option<String>,
}

// ! Newest end first, `limit` at most.
pub fn page(
    database: &impl Database,
    account_ids: Option<&[String]>,
    before: Option<JournalPredictionCursor>,
    limit: usize,
) -> Result<JournalPredictionsPage, DatabaseError> {
    let connection = database.connection();
    let accounts = account_ids.map(AccountIds::new);
    let mut conditions = vec![format!(
        "p.ended_at IS NOT NULL AND p.stake IS NULL AND p.status IN ('{RESOLVED}', '{CANCELED}')"
    )];

    if let Some(accounts) = &accounts {
        // ! The `+` keeps SQLite on the index of the ends: by account, it reads and sorts them all.
        conditions.push(format!("+{}", accounts.condition("p.")));
    }

    if before.is_some() {
        conditions.push("(p.ended_at, p.rowid) < (:before_at, :before_row)".to_owned());
    }

    let mut statement = connection
        .prepare(&format!(
            "SELECT p.rowid, p.id, p.account_id, COALESCE(a.login, ''), p.channel, p.title,
                    p.ended_at, p.status = '{CANCELED}', p.skip, p.winning_outcome,
                    (SELECT h.context FROM history h
                     WHERE h.at BETWEEN p.created_at - {CLOCK_SLACK_MS}
                                    AND p.ended_at + {CLOCK_SLACK_MS}
                       AND +h.kind = 'PREDICTION_SKIPPED'
                       AND +h.account_id = p.account_id
                       AND COALESCE(
                           json_extract(h.context, '$.prediction_id') = p.id,
                           h.detail = p.title AND json_extract(h.context, '$.channel') = p.channel)
                     ORDER BY h.at DESC, h.id DESC LIMIT 1),
                    p.created_at
             FROM prediction p LEFT JOIN account a ON a.id = p.account_id
             WHERE {}
             ORDER BY p.ended_at DESC, p.rowid DESC LIMIT :limit",
            conditions.join(" AND ")
        ))
        .map_err(|error| unreadable("the prediction table", error))?;
    let fetched = i64::try_from(limit).unwrap_or(i64::MAX).saturating_add(1);
    let before = before.map(|cursor| (cursor.before_at.as_millisecond(), cursor.before_row));
    let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &fetched)];

    if let Some(accounts) = &accounts {
        accounts.bind(&mut named);
    }

    if let Some((at, row)) = &before {
        named.push((":before_at", at));
        named.push((":before_row", row));
    }

    let mut rows: Vec<Row> = statement
        .query_map(named.as_slice(), |row| {
            Ok(Row {
                row: row.get(0)?,
                id: row.get(1)?,
                account_id: row.get(2)?,
                account_login: row.get(3)?,
                channel: row.get(4)?,
                title: row.get(5)?,
                ended_at: row.get(6)?,
                canceled: row.get(7)?,
                skip: row.get(8)?,
                winner: row.get(9)?,
                told: row.get(10)?,
                created_at: row.get(11)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let more = rows.len() > limit;

    rows.truncate(limit);

    let next = rows
        .last()
        .filter(|_| more)
        .map(|last| {
            Ok::<_, DatabaseError>(JournalPredictionCursor {
                before_at: date(last.ended_at)?,
                before_row: last.row,
            })
        })
        .transpose()?;
    let mut outcomes = connection.prepare(
        "SELECT id, title, COALESCE(close_points, bet_points, 0),
                COALESCE(close_users, bet_users, 0)
         FROM prediction_outcome WHERE account_id = ? AND prediction_id = ? ORDER BY position",
    )?;
    let predictions = rows
        .into_iter()
        .map(|row| {
            let outcomes = outcomes
                .query_map(params_from_iter([&row.account_id, &row.id]), |outcome| {
                    let id: String = outcome.get(0)?;

                    Ok(JournalPredictionOutcome {
                        title: outcome.get(1)?,
                        points: outcome.get(2)?,
                        users: outcome.get(3)?,
                        winner: row.winner.as_ref() == Some(&id),
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;

            Ok(JournalPrediction {
                created_at: date(row.created_at)?,
                ended_at: date(row.ended_at)?,
                // ! A reason a later version wrote is left out, never the line.
                skip: row
                    .skip
                    .and_then(|name| serde_json::from_value(name.into()).ok()),
                skip_numbers: row
                    .told
                    .and_then(|context| serde_json::from_str(&context).ok())
                    .unwrap_or_default(),
                id: row.id,
                row: row.row,
                account_id: row.account_id,
                account_login: row.account_login,
                channel: row.channel,
                title: row.title,
                canceled: row.canceled,
                outcomes,
            })
        })
        .collect::<Result<_, DatabaseError>>()?;

    Ok(JournalPredictionsPage { predictions, next })
}

fn date(at: i64) -> Result<Timestamp, DatabaseError> {
    Timestamp::from_millisecond(at).map_err(|_| unreadable("a prediction date", "out of range"))
}
