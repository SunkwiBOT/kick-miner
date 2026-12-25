// ! The prediction history in the app's own database: every prediction an
// account sees while its history is on, with the bet the app placed or why
// it placed none. Tables: `prediction` and `prediction_outcome`, created by
// the app's own schema, read beside `account(id, login)`, and those of `SCHEMA`.

use jiff::Timestamp;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::decision::Skip;
use super::event::{PredictionEvent, ACTIVE, CANCELED, LOCKED, RESOLVED};
use super::history::{
    BetResult, DecisionCheck, OutcomePoint, OutcomeRecord, OutcomeSnapshot, PredictionDetails,
    PredictionRecord, PredictionSnapshot,
};
use super::settings::{PredictionSettings, Strategy};
use crate::sql::{unreadable, AccountIds, Database, DatabaseError};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS prediction_loss (
    account_id TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    channel_id TEXT NOT NULL,
    channel    TEXT NOT NULL,
    lost       INTEGER NOT NULL,
    stopped_at INTEGER,
    PRIMARY KEY (account_id, channel_id)
) STRICT;

CREATE TABLE IF NOT EXISTS prediction_stake (
    account_id    TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    prediction_id TEXT NOT NULL,
    channel_id    TEXT NOT NULL,
    channel       TEXT NOT NULL,
    outcome       TEXT NOT NULL,
    stake         INTEGER NOT NULL,
    placed_at     INTEGER NOT NULL,
    confirmed     INTEGER NOT NULL,
    PRIMARY KEY (account_id, prediction_id)
) STRICT;

CREATE TABLE IF NOT EXISTS virtual_bet (
    account_id    TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    channel       TEXT NOT NULL,
    strategy_id   TEXT NOT NULL,
    prediction_id TEXT NOT NULL,
    outcome       TEXT NOT NULL,
    stake         INTEGER NOT NULL,
    placed_at     INTEGER NOT NULL,
    result        TEXT,
    payout        INTEGER,
    settled_at    INTEGER,
    PRIMARY KEY (account_id, channel, strategy_id, prediction_id)
) STRICT;
CREATE INDEX IF NOT EXISTS virtual_bet_open ON virtual_bet(account_id, prediction_id)
    WHERE result IS NULL;

CREATE TABLE IF NOT EXISTS prediction_detail (
    account_id     TEXT NOT NULL,
    prediction_id  TEXT NOT NULL,
    category       TEXT,
    planned_at     INTEGER,
    decided_at     INTEGER,
    settings       TEXT,
    checks         TEXT,
    balance_before INTEGER,
    balance_after  INTEGER,
    PRIMARY KEY (account_id, prediction_id),
    FOREIGN KEY (account_id, prediction_id) REFERENCES prediction(account_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE IF NOT EXISTS prediction_snapshot (
    account_id    TEXT NOT NULL,
    prediction_id TEXT NOT NULL,
    at            INTEGER NOT NULL,
    outcomes      TEXT NOT NULL,
    PRIMARY KEY (account_id, prediction_id, at),
    FOREIGN KEY (account_id, prediction_id) REFERENCES prediction(account_id, id) ON DELETE CASCADE
) STRICT;
";

// ! A prediction's window gives about twenty snapshots, its last numbers one more.
const SNAPSHOTS_PER_WINDOW: i64 = 20;

// ! Oldest first, at most the app's batch size at a time (`?2`), older than `?1`, the accounts that
// keep theirs for a time of their own (`?3`, a JSON list) left alone.
pub const PRUNE_SQL: &str = "DELETE FROM prediction WHERE rowid IN
     (SELECT rowid FROM prediction WHERE created_at < ?1
        AND account_id NOT IN (SELECT value FROM json_each(?3)) LIMIT ?2)";

// ! The same for one of those accounts (`?3`).
pub const PRUNE_ACCOUNT_SQL: &str = "DELETE FROM prediction WHERE rowid IN
     (SELECT rowid FROM prediction WHERE created_at < ?1 AND account_id = ?3 LIMIT ?2)";

// ! The numbers kept of an account's predictions (`?1`), some twenty rows each: removed on their own
// first, or each batch of predictions would take them all with it.
pub const SNAPSHOTS_OF_ACCOUNT_SQL: &str = "DELETE FROM prediction_snapshot WHERE rowid IN
     (SELECT rowid FROM prediction_snapshot WHERE account_id = ?1 LIMIT ?2)";

const ENDED: [&str; 2] = [RESOLVED, CANCELED];

pub struct PredictionDecision<'a> {
    pub category: Option<&'a str>,
    pub planned_at: Timestamp,
    pub decided_at: Timestamp,
    pub settings: &'a PredictionSettings,
    pub checks: &'a [DecisionCheck],
}

pub struct PredictionBet<'a> {
    pub strategy: Strategy,
    pub outcome_id: &'a str,
    pub reason: Option<String>,
    pub stake: i64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PredictionExportFilter<'a> {
    pub account_ids: Option<&'a [String]>,
    pub channels: Option<&'a [String]>,
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
}

// ! Strategies, skips and results are kept under their API names, the ones
// the export shows.
fn name(value: impl Serialize) -> Result<String, DatabaseError> {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => Ok(name),
        Ok(other) => Err(unreadable("a prediction name", other)),
        Err(error) => Err(unreadable("a prediction name", error)),
    }
}

fn time(millis: Option<i64>) -> Option<Timestamp> {
    millis.and_then(|millis| Timestamp::from_millisecond(millis).ok())
}

struct ExportRow {
    account_id: String,
    id: String,
    account: String,
    channel: String,
    title: String,
    created_at: i64,
    window_seconds: i64,
    locked_at: Option<i64>,
    ended_at: Option<i64>,
    status: String,
    winning_outcome: Option<String>,
    bet_at: Option<i64>,
    strategy: Option<String>,
    pick: Option<String>,
    pick_reason: Option<String>,
    stake: Option<i64>,
    result: Option<String>,
    payout: Option<i64>,
    skip: Option<String>,
    outcome: Option<OutcomeRecord>,
}

fn snapshot(points: Option<i64>, users: Option<i64>, odds: Option<f64>) -> Option<OutcomeSnapshot> {
    Some(OutcomeSnapshot {
        points: points?,
        users: users?,
        odds: odds?,
    })
}

impl ExportRow {
    fn record(self) -> Result<PredictionRecord, DatabaseError> {
        let created_at = Timestamp::from_millisecond(self.created_at)
            .map_err(|_| unreadable("a prediction date", "out of range"))?;

        Ok(PredictionRecord {
            id: self.id,
            account_id: self.account_id,
            account: self.account,
            channel: self.channel,
            title: self.title,
            created_at,
            window_seconds: self.window_seconds,
            locked_at: time(self.locked_at),
            ended_at: time(self.ended_at),
            status: self.status,
            winning_outcome_id: self.winning_outcome,
            bet_at: time(self.bet_at),
            strategy: self.strategy,
            picked_outcome_id: self.pick,
            pick_reason: self.pick_reason,
            stake: self.stake,
            result: self.result,
            payout: self.payout,
            skip_reason: self.skip,
            outcomes: self.outcome.into_iter().collect(),
            details: None,
        })
    }
}

// ! Every update the platform sends for the prediction: its header, its outcome
// titles and, once betting is over, the closing numbers.
pub fn record(
    database: &impl Database,
    account_id: &str,
    channel: &str,
    event: &PredictionEvent,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let status = event.status.as_str();
    let closed = status != ACTIVE;
    let seen_locked = (status == LOCKED).then_some(now.as_millisecond());
    let seen_ended = ENDED.contains(&status).then_some(now.as_millisecond());
    let mut connection = database.connection();
    let transaction = connection.transaction()?;
    let written = transaction.execute(
        "INSERT INTO prediction(account_id, id, channel, title, created_at, window_seconds,
                                locked_at, ended_at, status, winning_outcome)
         SELECT ?1, ?2, ?3, ?4, ?5, ?6, COALESCE(?7, ?11), COALESCE(?8, ?12), ?9, ?10
         WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)
         ON CONFLICT(account_id, id) DO UPDATE SET
             channel = excluded.channel,
             title = excluded.title,
             window_seconds = excluded.window_seconds,
             locked_at = COALESCE(?7, prediction.locked_at, ?11),
             ended_at = COALESCE(?8, prediction.ended_at, ?12),
             status = excluded.status,
             winning_outcome = COALESCE(excluded.winning_outcome, prediction.winning_outcome)",
        params![
            account_id,
            event.id,
            channel,
            event.title,
            event.created_at.as_millisecond(),
            event.window_seconds,
            event.locked_at.map(|at| at.as_millisecond()),
            event.ended_at.map(|at| at.as_millisecond()),
            status,
            event.winning_outcome_id,
            seen_locked,
            seen_ended,
        ],
    )?;

    if written == 0 {
        return Ok(());
    }

    {
        let mut outcome = transaction.prepare_cached(
            "INSERT INTO prediction_outcome(account_id, prediction_id, id, position, title, color,
                                            close_points, close_users, close_odds)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(account_id, prediction_id, id) DO UPDATE SET
                 position = excluded.position,
                 title = excluded.title,
                 color = excluded.color,
                 close_points = COALESCE(excluded.close_points, close_points),
                 close_users = COALESCE(excluded.close_users, close_users),
                 close_odds = COALESCE(excluded.close_odds, close_odds)",
        )?;

        for (position, o) in event.outcomes.iter().enumerate() {
            outcome.execute(params![
                account_id,
                event.id,
                o.id,
                position as i64,
                o.title,
                o.color,
                closed.then_some(o.total_points),
                closed.then_some(o.total_users),
                closed.then_some(o.odds),
            ])?;
        }
    }

    transaction.commit()?;

    Ok(())
}

// ! Taken once, at the first bet time reached: a later look at the same
// prediction leaves these numbers alone.
pub fn record_bet_time(
    database: &impl Database,
    account_id: &str,
    event: &PredictionEvent,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let mut connection = database.connection();
    let transaction = connection.transaction()?;
    let first = transaction.execute(
        "UPDATE prediction SET bet_at = ?3 WHERE account_id = ?1 AND id = ?2 AND bet_at IS NULL",
        params![account_id, event.id, now.as_millisecond()],
    )?;

    if first == 0 {
        return Ok(());
    }

    {
        let mut outcome = transaction.prepare_cached(
            "UPDATE prediction_outcome SET bet_points = ?4, bet_users = ?5, bet_odds = ?6
             WHERE account_id = ?1 AND prediction_id = ?2 AND id = ?3",
        )?;

        for o in &event.outcomes {
            outcome.execute(params![
                account_id,
                event.id,
                o.id,
                o.total_points,
                o.total_users,
                o.odds,
            ])?;
        }
    }

    transaction.commit()?;

    Ok(())
}

pub fn record_bet(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    bet: &PredictionBet,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "UPDATE prediction
         SET strategy = ?3, pick = ?4, pick_reason = ?5, stake = ?6, skip = NULL
         WHERE account_id = ?1 AND id = ?2",
        params![
            account_id,
            event_id,
            name(bet.strategy)?,
            bet.outcome_id,
            bet.reason,
            bet.stake,
        ],
    )?;

    Ok(())
}

// ! A later look may find another reason, never one over a placed bet.
pub fn record_skip(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    skip: Skip,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "UPDATE prediction SET skip = ?3 WHERE account_id = ?1 AND id = ?2 AND stake IS NULL",
        params![account_id, event_id, name(skip)?],
    )?;

    Ok(())
}

// ! The platform's own word on the account's bet: the app's echo changes
// nothing, a bet placed elsewhere is kept without a strategy.
pub fn record_made(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    outcome_id: &str,
    points: i64,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "UPDATE prediction SET pick = COALESCE(pick, ?3), stake = COALESCE(stake, ?4)
         WHERE account_id = ?1 AND id = ?2",
        params![account_id, event_id, outcome_id, points],
    )?;

    Ok(())
}

pub fn record_result(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    result: BetResult,
    payout: i64,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "UPDATE prediction SET result = ?3, payout = ?4 WHERE account_id = ?1 AND id = ?2",
        params![account_id, event_id, name(result)?, payout],
    )?;

    Ok(())
}

// ! Newest first, each with its outcomes in the platform's order.
pub fn read(
    database: &impl Database,
    filter: &PredictionExportFilter,
    limit: usize,
) -> Result<Vec<PredictionRecord>, DatabaseError> {
    let connection = database.connection();
    let account_param = filter.account_ids.map(AccountIds::new);
    let channel_keys: Vec<String> = filter
        .channels
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(index, _)| format!(":channel{index}"))
        .collect();
    let since = filter.since.map(|at| at.as_millisecond());
    let until = filter.until.map(|at| at.as_millisecond());
    let mut conditions = Vec::new();

    if let Some(param) = &account_param {
        conditions.push(param.condition("p."));
    }

    if filter.channels.is_some() {
        conditions.push(if channel_keys.is_empty() {
            "0".to_owned()
        } else {
            format!("p.channel IN ({})", channel_keys.join(", "))
        });
    }

    if since.is_some() {
        conditions.push("p.created_at >= :since".to_owned());
    }

    if until.is_some() {
        conditions.push("p.created_at < :until".to_owned());
    }

    if conditions.is_empty() {
        conditions.push("1".to_owned());
    }

    let sql = format!(
        "WITH picked AS (
             SELECT p.rowid AS seq, p.* FROM prediction p
             WHERE {}
             ORDER BY p.created_at DESC, p.rowid DESC LIMIT :limit
         )
         SELECT picked.account_id, picked.id, COALESCE(a.login, ''), picked.channel,
                picked.title, picked.created_at, picked.window_seconds, picked.locked_at,
                picked.ended_at, picked.status, picked.winning_outcome, picked.bet_at,
                picked.strategy, picked.pick, picked.pick_reason, picked.stake,
                picked.result, picked.payout, picked.skip,
                o.id, o.title, o.color, o.bet_points, o.bet_users, o.bet_odds,
                o.close_points, o.close_users, o.close_odds
         FROM picked
         LEFT JOIN account a ON a.id = picked.account_id
         LEFT JOIN prediction_outcome o
             ON o.account_id = picked.account_id AND o.prediction_id = picked.id
         ORDER BY picked.created_at DESC, picked.seq DESC, o.position",
        conditions.join(" AND ")
    );
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| unreadable("the prediction table", error))?;
    let limit = limit as i64;
    let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &limit)];

    if let Some(param) = &account_param {
        param.bind(&mut named);
    }

    for (key, channel) in channel_keys.iter().zip(filter.channels.unwrap_or_default()) {
        named.push((key.as_str(), channel));
    }

    if let Some(since) = &since {
        named.push((":since", since));
    }

    if let Some(until) = &until {
        named.push((":until", until));
    }

    let rows: Vec<ExportRow> = statement
        .query_map(named.as_slice(), |row| {
            let outcome = row
                .get::<_, Option<String>>(19)?
                .map(|id| -> rusqlite::Result<OutcomeRecord> {
                    Ok(OutcomeRecord {
                        id,
                        title: row.get(20)?,
                        color: row.get(21)?,
                        at_bet: snapshot(row.get(22)?, row.get(23)?, row.get(24)?),
                        at_close: snapshot(row.get(25)?, row.get(26)?, row.get(27)?),
                    })
                })
                .transpose()?;

            Ok(ExportRow {
                account_id: row.get(0)?,
                id: row.get(1)?,
                account: row.get(2)?,
                channel: row.get(3)?,
                title: row.get(4)?,
                created_at: row.get(5)?,
                window_seconds: row.get(6)?,
                locked_at: row.get(7)?,
                ended_at: row.get(8)?,
                status: row.get(9)?,
                winning_outcome: row.get(10)?,
                bet_at: row.get(11)?,
                strategy: row.get(12)?,
                pick: row.get(13)?,
                pick_reason: row.get(14)?,
                stake: row.get(15)?,
                result: row.get(16)?,
                payout: row.get(17)?,
                skip: row.get(18)?,
                outcome,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut records: Vec<PredictionRecord> = Vec::new();

    for row in rows {
        if let Some(last) = records
            .last_mut()
            .filter(|last| last.account_id == row.account_id && last.id == row.id)
        {
            last.outcomes.extend(row.outcome);
        } else {
            records.push(row.record()?);
        }
    }

    drop(statement);

    for record in &mut records {
        record.details = details(&connection, record)?;
    }

    Ok(records)
}

fn details(
    connection: &rusqlite::Connection,
    record: &PredictionRecord,
) -> Result<Option<PredictionDetails>, DatabaseError> {
    let closes_at = record
        .created_at
        .checked_add(jiff::SignedDuration::from_secs(record.window_seconds))
        .unwrap_or(record.created_at);
    let kept = connection
        .prepare_cached(
            "SELECT category, planned_at, decided_at, settings, checks, balance_before, balance_after
             FROM prediction_detail WHERE account_id = ?1 AND prediction_id = ?2",
        )?
        .query_row(params![record.account_id, record.id], |row| {
            Ok((
                PredictionDetails {
                    category: row.get(0)?,
                    planned_at: time(row.get(1)?),
                    decided_at: time(row.get(2)?),
                    closes_at,
                    settings: None,
                    checks: Vec::new(),
                    balance_before: row.get(5)?,
                    balance_after: row.get(6)?,
                    snapshots: Vec::new(),
                },
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })
        .optional()?;
    let Some((mut details, settings, checks)) = kept else {
        return Ok(None);
    };
    let read = |error| unreadable("a prediction's details", error);

    details.settings = settings
        .map(|settings| serde_json::from_str(&settings))
        .transpose()
        .map_err(read)?;
    details.checks = checks
        .map(|checks| serde_json::from_str(&checks))
        .transpose()
        .map_err(read)?
        .unwrap_or_default();

    let mut statement = connection.prepare_cached(
        "SELECT at, outcomes FROM prediction_snapshot
         WHERE account_id = ?1 AND prediction_id = ?2 ORDER BY at",
    )?;
    let snapshots: Vec<(i64, String)> = statement
        .query_map(params![record.account_id, record.id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    for (at, outcomes) in snapshots {
        details.snapshots.push(PredictionSnapshot {
            at: time(Some(at)).ok_or_else(|| unreadable("a prediction date", "out of range"))?,
            outcomes: serde_json::from_str(&outcomes).map_err(read)?,
        });
    }

    Ok(Some(details))
}

// ! The numbers as the prediction moves: at most one per share of its window, and the last ones
// once it no longer takes bets.
pub fn record_snapshot(
    database: &impl Database,
    account_id: &str,
    event: &PredictionEvent,
    category: Option<&str>,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let outcomes: Vec<OutcomePoint> = event
        .outcomes
        .iter()
        .map(|o| OutcomePoint {
            points: o.total_points,
            users: o.total_users,
            largest_bet: o.top_points,
            odds: o.odds,
        })
        .collect();
    let outcomes = serde_json::to_string(&outcomes)
        .map_err(|error| unreadable("a prediction's details", error))?;
    let gap = if event.status == ACTIVE {
        event.window_seconds.saturating_mul(1_000) / SNAPSHOTS_PER_WINDOW
    } else {
        0
    };
    let mut connection = database.connection();
    let transaction = connection.transaction()?;

    transaction.execute(
        "INSERT INTO prediction_detail(account_id, prediction_id, category)
         SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM prediction WHERE account_id = ?1 AND id = ?2)
         ON CONFLICT(account_id, prediction_id) DO UPDATE SET
             category = COALESCE(category, excluded.category)",
        params![account_id, event.id, category],
    )?;
    transaction.execute(
        "INSERT OR IGNORE INTO prediction_snapshot(account_id, prediction_id, at, outcomes)
         SELECT ?1, ?2, ?3, ?4
         WHERE EXISTS (SELECT 1 FROM prediction WHERE account_id = ?1 AND id = ?2)
           AND NOT EXISTS (SELECT 1 FROM prediction_snapshot
                           WHERE account_id = ?1 AND prediction_id = ?2
                             AND (at > ?3 - ?5 OR outcomes = ?4))",
        params![account_id, event.id, now.as_millisecond(), outcomes, gap],
    )?;
    transaction.commit()?;

    Ok(())
}

pub fn record_decision(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    decision: &PredictionDecision,
) -> Result<(), DatabaseError> {
    let read = |error| unreadable("a prediction's details", error);

    database.connection().execute(
        "UPDATE prediction_detail
         SET category = COALESCE(?3, category), planned_at = ?4, decided_at = ?5,
             settings = ?6, checks = ?7
         WHERE account_id = ?1 AND prediction_id = ?2",
        params![
            account_id,
            event_id,
            decision.category,
            decision.planned_at.as_millisecond(),
            decision.decided_at.as_millisecond(),
            serde_json::to_string(decision.settings).map_err(read)?,
            serde_json::to_string(decision.checks).map_err(read)?,
        ],
    )?;

    Ok(())
}

// ! The first word on each stays: the credit and the result come in either order.
pub fn record_balances(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    before: Option<i64>,
    after: Option<i64>,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "UPDATE prediction_detail
         SET balance_before = COALESCE(balance_before, ?3), balance_after = COALESCE(balance_after, ?4)
         WHERE account_id = ?1 AND prediction_id = ?2",
        params![account_id, event_id, before, after],
    )?;

    Ok(())
}
