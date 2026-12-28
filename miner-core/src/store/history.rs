use std::collections::{BTreeMap, HashMap};

use jiff::Timestamp;
use rusqlite::{params, OptionalExtension};

use miner_kit::sql::AccountIds;
use miner_kit::watches::{self, RunStart};

use super::{foreign_data, json_error, Store};
use crate::error::{Error, Result};
use crate::events::{EventCategory, EventContext, EventKind, MinerEvent, Notice};

// ! Only the conditions a page sets, so SQLite picks an index for them: a
// condition written `(?1 IS NULL OR ...)` makes it read the table row by row.
const WATCHES_CLOSED_KEY: &str = "watches_closed";

fn page_conditions(account_ids: Option<&AccountIds>, before: bool, table: &str) -> String {
    let mut conditions = Vec::new();

    if let Some(param) = account_ids {
        conditions.push(param.condition(table));
    }

    if before {
        conditions.push(format!("{table}id < :before"));
    }

    conditions
        .iter()
        .map(|condition| format!(" AND {condition}"))
        .collect()
}

// ! One read per kind through the kind index, each cut at the page size: a
// plain `kind IN (...)` sorts every matching row. Kinds are fixed names,
// never user input: they are written into the SQL.
fn kinds_condition(
    filter: &HistoryFilter,
    account_ids: Option<&AccountIds>,
    before: bool,
) -> String {
    if filter.category.is_none() && filter.kinds.is_none() {
        return "1".to_owned();
    }

    let conditions = page_conditions(account_ids, before, "");
    let branches: Vec<String> = EventKind::ALL
        .into_iter()
        .filter(|kind| filter.kinds.is_none_or(|kinds| kinds.contains(kind)))
        .filter_map(|kind| {
            // ! A generic Info or Error line carries no miner of its own: its
            // category comes only from the miner tagged in its context.
            let tags_miner = kind.follows_miner() || kind.generic();
            let miner = match filter.category {
                None => "",
                Some(EventCategory::Drops) if tags_miner => {
                    " AND json_extract(context, '$.miner') = 'DROPS'"
                }
                Some(EventCategory::Points) if tags_miner => {
                    " AND json_extract(context, '$.miner') = 'POINTS'"
                }
                Some(EventCategory::Level) if tags_miner => {
                    " AND json_extract(context, '$.miner') = 'LEVEL'"
                }
                Some(EventCategory::Other) if tags_miner => {
                    " AND json_extract(context, '$.miner') IS NULL"
                }
                Some(category) if kind.category(None) == category => "",
                Some(_) => return None,
            };

            Some(format!(
                "SELECT id FROM (SELECT id FROM history WHERE kind = '{}'{miner}{conditions}
                     ORDER BY id DESC LIMIT :limit)",
                kind.as_str()
            ))
        })
        .collect();

    if branches.is_empty() {
        return "0".to_owned();
    }

    format!("h.id IN ({})", branches.join(" UNION ALL "))
}

pub(super) fn history_sql(
    filter: &HistoryFilter,
    account_ids: Option<&AccountIds>,
    before: bool,
) -> String {
    let kinds = kinds_condition(filter, account_ids, before);
    let conditions = page_conditions(account_ids, before, "h.");

    format!(
        "SELECT h.id, h.account_id, h.at, h.kind, h.title, h.detail, h.context,
                COALESCE(a.login, '')
         FROM history h LEFT JOIN account a ON a.id = h.account_id
         WHERE {kinds}{conditions}
         ORDER BY h.id DESC LIMIT :limit"
    )
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HistoryFilter<'a> {
    pub account_ids: Option<&'a [String]>,
    pub category: Option<EventCategory>,
    pub kinds: Option<&'a [EventKind]>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HistoryExportFilter<'a> {
    pub account_ids: Option<&'a [String]>,
}

// ! Always bounded by a date range: never the whole retention window.
#[derive(Debug, Clone, Copy)]
pub struct HistoryStatsFilter<'a> {
    pub account_ids: Option<&'a [String]>,
    pub since: Timestamp,
    pub until: Timestamp,
}

#[derive(Debug, Clone, Copy)]
pub struct HistoryCurveFilter<'a> {
    pub account_id: &'a str,
    pub channel: &'a str,
    pub since: Timestamp,
    pub until: Timestamp,
}

// ! One day's total for one reason, and the channels it came from: the first
// ones by points, and how many there were in all.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DayReasonPoints {
    pub day_start: Timestamp,
    pub reason: String,
    pub points: i64,
    pub channels: Vec<(String, i64)>,
    pub channel_count: u32,
}

// ! Parsed outside the SQLite callback: that callback can only fail the whole
// page, and one broken entry must cost only itself.
struct HistoryRow {
    id: i64,
    account_id: String,
    account_login: String,
    at: i64,
    kind: String,
    title: String,
    detail: Option<String>,
    context: String,
}

impl HistoryRow {
    fn read(row: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            account_id: row.get(1)?,
            at: row.get(2)?,
            kind: row.get(3)?,
            title: row.get(4)?,
            detail: row.get(5)?,
            context: row.get(6)?,
            account_login: row.get(7)?,
        })
    }

    fn event(self) -> Result<MinerEvent> {
        let kind = EventKind::from_name(&self.kind)
            .ok_or_else(|| unreadable("its kind", "unknown name"))?;
        let context: EventContext = serde_json::from_str(&self.context)
            .map_err(|error| unreadable("its context", json_error(&error)))?;
        let at = Timestamp::from_millisecond(self.at)
            .map_err(|_| unreadable("its date", "out of range"))?;
        let id = u64::try_from(self.id).map_err(|_| unreadable("its id", "out of range"))?;
        let mut event = MinerEvent {
            id,
            account_id: self.account_id,
            account_login: self.account_login,
            at,
            kind,
            category: EventCategory::default(),
            title: self.title,
            detail: self.detail,
            context,
            site: Vec::new(),
            silent: false,
        };

        event.restore_miner();
        event.categorize();

        Ok(event)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DayFigures {
    pub points: i64,
    pub minutes: i64,
    pub bets_won: u32,
    pub bets_lost: u32,
    pub drops: u32,
}

const DAY_KINDS: [EventKind; 3] = [
    EventKind::PointsEarned,
    EventKind::PredictionResult,
    EventKind::DropClaimed,
];

// ! Kinds are fixed names, never user input: they are written into the SQL.
fn day_sql(
    columns: &str,
    kinds: &[EventKind],
    account_ids: Option<&AccountIds>,
    end: &str,
) -> String {
    let kinds: Vec<String> = kinds
        .iter()
        .map(|kind| format!("'{}'", kind.as_str()))
        .collect();
    let accounts = account_ids.map_or_else(String::new, |param| {
        format!(" AND {}", param.condition("h."))
    });

    format!(
        "SELECT {columns}
         FROM history h
         WHERE h.kind IN ({}) AND h.at >= :since AND h.at < :until{accounts}
         {end}",
        kinds.join(", ")
    )
}

fn readable(rows: Vec<HistoryRow>) -> Vec<MinerEvent> {
    rows.into_iter()
        .filter_map(|row| {
            let id = row.id;

            row.event()
                .inspect_err(|error| tracing::warn!(id, "history entry skipped: {error}"))
                .ok()
        })
        .collect()
}

// ! One line that does not read costs only itself: it is skipped with this
// reason, the rest of the data folder is not in question.
fn unreadable(what: &str, detail: impl std::fmt::Display) -> Error {
    Error::Storage(format!("{what} does not read ({detail})"))
}

impl Store {
    pub fn push_history(&self, event: &MinerEvent) -> Result<u64> {
        self.insert_history(
            event,
            "INSERT INTO history(account_id, at, kind, title, detail, context) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
        )?
        .ok_or_else(|| Error::Storage("history line not written".to_owned()))
    }

    // ! A drop waiting for its game account link is told once: the journal
    // keeps that across restarts, for as long as it keeps the line.
    pub fn told_unlinked(&self, account_id: &str, drop_id: &str) -> Result<bool> {
        self.told(account_id, EventKind::DropUnlinked, "$.drop_id", drop_id)
    }

    // ! Same for a campaign of the user's own not farmed until its game account is linked.
    pub fn told_campaign_unlinked(&self, account_id: &str, campaign_id: &str) -> Result<bool> {
        self.told(
            account_id,
            EventKind::CampaignUnlinked,
            "$.campaign_id",
            campaign_id,
        )
    }

    // ! Same for a notice about a moment, such as the end of a day.
    pub fn told_notice(
        &self,
        account_id: &str,
        notice: Notice,
        ends_at: Timestamp,
    ) -> Result<bool> {
        let connection = self.lock();

        Ok(connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM history WHERE account_id = ?1
             AND json_extract(context, '$.notice') = json_extract(?2, '$')
             AND json_extract(context, '$.ends_at') = ?3)",
            params![
                account_id,
                serde_json::to_string(&notice)?,
                ends_at.to_string()
            ],
            |row| row.get(0),
        )?)
    }

    fn told(&self, account_id: &str, kind: EventKind, path: &str, id: &str) -> Result<bool> {
        let connection = self.lock();

        Ok(connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM history WHERE account_id = ?1 AND kind = ?2
             AND json_extract(context, ?3) = ?4)",
            params![account_id, kind.as_str(), path, id],
            |row| row.get(0),
        )?)
    }

    fn insert_history(&self, event: &MinerEvent, sql: &str) -> Result<Option<u64>> {
        let stored = event.stored();
        let connection = self.lock();
        let written = connection.execute(
            sql,
            params![
                stored.account_id,
                stored.at.as_millisecond(),
                stored.kind.as_str(),
                stored.title,
                stored.detail,
                serde_json::to_string(&stored.context)?,
            ],
        )?;

        if written == 0 {
            return Ok(None);
        }

        u64::try_from(connection.last_insert_rowid())
            .map(Some)
            .map_err(|_| Error::Storage("history id out of range".to_owned()))
    }

    pub fn history(
        &self,
        filter: &HistoryFilter,
        before_id: Option<u64>,
        limit: usize,
    ) -> Result<(Vec<MinerEvent>, Option<u64>)> {
        let connection = self.lock();
        let before = before_id.map(|id| i64::try_from(id).unwrap_or(i64::MAX));
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut statement = connection
            .prepare(&history_sql(
                filter,
                account_param.as_ref(),
                before.is_some(),
            ))
            .map_err(|error| foreign_data("the history table", error))?;
        let fetched = (limit + 1) as i64;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &fetched)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        if let Some(before) = &before {
            named.push((":before", before));
        }

        let mut rows: Vec<HistoryRow> = statement
            .query_map(named.as_slice(), HistoryRow::read)?
            .collect::<rusqlite::Result<_>>()?;

        // ! The page and its cursor follow the stored rows, so a skipped row
        // never ends the journal early.
        let next = if rows.len() > limit {
            rows.truncate(limit);
            rows.last().and_then(|row| u64::try_from(row.id).ok())
        } else {
            None
        };

        let events = readable(rows);

        Ok((events, next))
    }

    // ! For the claimed-drops CSV export: one claim per row, most recent
    // first, over the whole account (or account filter) and period asked.
    pub fn claimed_drops(
        &self,
        filter: &HistoryExportFilter,
        limit: usize,
    ) -> Result<Vec<MinerEvent>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec!["h.kind = 'DROP_CLAIMED'".to_owned()];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT h.id, h.account_id, h.at, h.kind, h.title, h.detail, h.context,
                    COALESCE(a.login, '')
             FROM history h LEFT JOIN account a ON a.id = h.account_id
             WHERE {}
             ORDER BY h.at DESC, h.id DESC LIMIT :limit",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let limit = limit as i64;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![(":limit", &limit)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<HistoryRow> = statement
            .query_map(named.as_slice(), HistoryRow::read)?
            .collect::<rusqlite::Result<_>>()?;

        Ok(readable(rows))
    }
    // ! Unlimited, unlike `claimed_drops`: the category breakdown and the
    // truncation flag must reflect every matching claim, not just the page
    // capped for the CSV body.
    pub fn claimed_drops_counts(
        &self,
        filter: &HistoryExportFilter,
    ) -> Result<(Vec<(String, u32)>, u64)> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec!["h.kind = 'DROP_CLAIMED'".to_owned()];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT COALESCE(json_extract(h.context, '$.category'), ''), COUNT(*)
             FROM history h
             WHERE {}
             GROUP BY 1",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let counts: Vec<(String, u32)> = statement
            .query_map(named.as_slice(), |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let total = counts.iter().map(|(_, count)| u64::from(*count)).sum();

        Ok((counts, total))
    }

    // ! One GROUP BY per metric over the caller's own range, not the
    // account's full retention; `POINTS_EARNED` is the single kind summed
    // (it is every rise of a balance, whatever caused it, so none
    // is counted twice). Bucketed in Rust against the caller's sorted
    // `day_boundaries` (`partition_point`) rather than a SQL `GROUP BY`,
    // since those cut points are a caller-supplied, non-uniform list.
    pub fn points_by_day(
        &self,
        filter: &HistoryStatsFilter,
        day_boundaries: &[Timestamp],
        channels_max: usize,
    ) -> Result<Vec<DayReasonPoints>> {
        if day_boundaries.is_empty() {
            return Ok(Vec::new());
        }

        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind = 'POINTS_EARNED'".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT h.at,
                    COALESCE(json_extract(h.context, '$.reason'), '') AS reason,
                    COALESCE(json_extract(h.context, '$.earned'), 0) AS points,
                    json_extract(h.context, '$.channel') AS channel
             FROM history h
             WHERE {}",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<(i64, String, i64, Option<String>)> = statement
            .query_map(named.as_slice(), |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<rusqlite::Result<_>>()?;

        let mut boundary_millis: Vec<i64> =
            day_boundaries.iter().map(|t| t.as_millisecond()).collect();

        // ! Backstop: the caller (`manager::history_stats`) already floors
        // every boundary to `since`, but a boundary below it would otherwise
        // drop every row up to the real first boundary.
        if let Some(first) = boundary_millis.first_mut() {
            *first = (*first).max(since);
        }
        let mut totals: BTreeMap<(i64, String), (i64, HashMap<String, i64>)> = BTreeMap::new();

        for (at, reason, points, channel) in rows {
            let index = boundary_millis.partition_point(|boundary| *boundary <= at);

            // ! Before the first boundary: outside every day the caller asked for.
            if index == 0 {
                continue;
            }

            let (total, channels) = totals
                .entry((boundary_millis[index - 1], reason))
                .or_default();

            *total += points;

            if let Some(channel) = channel {
                *channels.entry(channel).or_insert(0) += points;
            }
        }

        Ok(totals
            .into_iter()
            .map(|((at, reason), (points, channels))| {
                let channel_count = u32::try_from(channels.len()).unwrap_or(u32::MAX);
                let mut channels: Vec<(String, i64)> = channels.into_iter().collect();

                channels.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                channels.truncate(channels_max);

                DayReasonPoints {
                    day_start: Timestamp::from_millisecond(at).unwrap_or_default(),
                    reason,
                    points,
                    channels,
                    channel_count,
                }
            })
            .collect())
    }

    // ! The last claim the journal holds per drop of the account: Kick gives no claim date, so a
    // drop claimed before the journal's retention, or outside the miner, has none.
    pub fn claimed_drop_dates(&self, account_id: &str) -> Result<HashMap<String, Timestamp>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT json_extract(context, '$.drop_id'), MAX(at)
                 FROM history
                 WHERE kind = 'DROP_CLAIMED'
                   AND account_id = ?1
                   AND json_extract(context, '$.drop_id') IS NOT NULL
                 GROUP BY 1",
            )
            .map_err(|error| foreign_data("the history table", error))?;
        let rows: Vec<(String, i64)> = statement
            .query_map([account_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;

        Ok(rows
            .into_iter()
            .filter_map(|(drop_id, at)| Some((drop_id, Timestamp::from_millisecond(at).ok()?)))
            .collect())
    }

    // ! `None` for a claim stored before the campaign's category was known,
    // or without one in the drop's own data: the UI labels it, not a
    // server-chosen placeholder string merged into a real one.
    pub fn drops_by_category(
        &self,
        filter: &HistoryStatsFilter,
    ) -> Result<Vec<(Option<String>, u32)>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind = 'DROP_CLAIMED'".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT NULLIF(json_extract(h.context, '$.category'), ''), COUNT(*)
             FROM history h
             WHERE {}
             GROUP BY 1
             ORDER BY 2 DESC",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<(Option<String>, u32)> = statement
            .query_map(named.as_slice(), |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;

        Ok(rows)
    }

    // ! `POINTS_EARNED` is the single source for earned points (see
    // `points_by_day`); every rise of a balance already carries its
    // channel there, so no other kind is needed to attribute a streamer's
    // total.
    pub fn streamer_points(
        &self,
        filter: &HistoryStatsFilter,
        limit: usize,
    ) -> Result<Vec<(String, i64)>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind = 'POINTS_EARNED'".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
            "json_extract(h.context, '$.channel') IS NOT NULL".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT json_extract(h.context, '$.channel'),
                    SUM(COALESCE(json_extract(h.context, '$.earned'), 0))
             FROM history h
             WHERE {}
             GROUP BY 1
             ORDER BY 2 DESC
             LIMIT :limit",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let limit = limit as i64;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until), (":limit", &limit)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<(String, i64)> = statement
            .query_map(named.as_slice(), |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;

        Ok(rows)
    }

    // ! Paired in order, not guessed: the account's own `WatchStarted`/
    // `WatchStopped` timestamps give a real duration, something no single
    // event carries. A start while one is open is the same watch going on
    // with another purpose, not a new one. A session still running (no stop
    // at all) contributes nothing, rather than estimating one, unless the
    // caller knows it is still `running`: it then counts up to `until`; a
    // session that straddles `since` (started earlier, stopped inside the
    // window) counts only its part inside `[since, until)`, and so does one
    // that a later stop ends.
    fn watched_millis(
        &self,
        filter: &HistoryStatsFilter,
        running: &[(String, String)],
    ) -> Result<HashMap<String, i64>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind IN ('WATCH_STARTED', 'WATCH_STOPPED')".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
            "json_extract(h.context, '$.channel') IS NOT NULL".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let of_account = account_param.as_ref().map_or_else(String::new, |param| {
            format!(" AND {}", param.condition("h."))
        });

        // ! Only the window's own rows, read through the `at` index: the
        // journal before `since` is asked once per channel whose first row is
        // a stop, for the one transition just before it.
        let sql = format!(
            "SELECT h.account_id, json_extract(h.context, '$.channel'), h.kind, h.at, h.id
             FROM history h WHERE {}
             UNION ALL
             SELECT h.account_id, json_extract(h.context, '$.channel'), 'WATCH_STOPPED', e.at, e.id
             FROM watch_end e JOIN history h ON h.id = e.id
             WHERE e.at >= :since AND e.at < :until{of_account}
             ORDER BY 1, 2, 5, 3",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let mut before = connection
            .prepare(
                "SELECT CASE WHEN EXISTS (SELECT 1 FROM watch_end e
                                          WHERE e.id = history.id AND e.at < ?3)
                             THEN 'WATCH_STOPPED' ELSE kind END, at FROM history
                 WHERE account_id = ?1 AND id <= ?2 AND at < ?3
                   AND kind IN ('WATCH_STARTED', 'WATCH_STOPPED')
                   AND json_extract(context, '$.channel') = ?4
                 ORDER BY id DESC LIMIT 1",
            )
            .map_err(|error| foreign_data("the history table", error))?;
        // ! Through `at`: a window that ends now has nothing after it to look at.
        let mut after = connection
            .prepare(
                "SELECT kind FROM (
                     SELECT id, kind FROM history INDEXED BY history_at
                     WHERE account_id = ?1 AND at >= ?2
                       AND kind IN ('WATCH_STARTED', 'WATCH_STOPPED')
                       AND json_extract(context, '$.channel') = ?3
                     UNION ALL
                     SELECT e.id, 'WATCH_STOPPED' FROM watch_end e JOIN history h ON h.id = e.id
                     WHERE h.account_id = ?1 AND e.at >= ?2
                       AND json_extract(h.context, '$.channel') = ?3)
                 ORDER BY id LIMIT 1",
            )
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let mut rows = statement.query(named.as_slice())?;
        let mut watched: HashMap<String, i64> = HashMap::new();
        let mut pair: Option<(String, String)> = None;
        let mut open: Option<i64> = None;
        let mut cut: Vec<((String, String), i64)> = Vec::new();
        let mut unseen: Vec<&(String, String)> = running.iter().collect();
        let mut run_on = |watched: &mut HashMap<String, i64>,
                          pair: Option<(String, String)>,
                          open: Option<i64>| {
            let Some(pair) = pair else {
                return;
            };
            let known = unseen.len();

            unseen.retain(|running| **running != pair);

            let Some(started_at) = open else {
                return;
            };

            if unseen.len() < known {
                *watched.entry(pair.1).or_insert(0) += until - started_at.max(since);
            } else {
                cut.push((pair, started_at));
            }
        };

        while let Some(row) = rows.next()? {
            let (account_id, login, kind, at, id): (String, String, String, i64, i64) = (
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            );
            let started = kind == "WATCH_STARTED";

            if pair
                .as_ref()
                .is_none_or(|(a, l)| *a != account_id || *l != login)
            {
                run_on(&mut watched, pair.take(), open.take());

                if !started {
                    let last: Option<(String, i64)> = before
                        .query_row(rusqlite::params![account_id, id, since, login], |row| {
                            Ok((row.get(0)?, row.get(1)?))
                        })
                        .optional()?;

                    open = last
                        .filter(|(kind, _)| kind == "WATCH_STARTED")
                        .map(|(_, at)| at);
                }

                pair = Some((account_id, login.clone()));
            }

            if started {
                open.get_or_insert(at);
            } else if let Some(started_at) = open.take() {
                let from = started_at.max(since);

                if at > from {
                    *watched.entry(login).or_insert(0) += at - from;
                }
            }
        }

        run_on(&mut watched, pair.take(), open.take());

        for ((account_id, login), started_at) in cut {
            let next: Option<String> = after
                .query_row(params![account_id, until, login], |row| row.get(0))
                .optional()?;

            if next.is_some_and(|kind| kind == "WATCH_STOPPED") {
                *watched.entry(login).or_insert(0) += until - started_at.max(since);
            }
        }

        // ! Running since before the window, without a row in it.
        for (account_id, login) in unseen {
            let last: Option<(String, i64)> = before
                .query_row(
                    rusqlite::params![account_id, i64::MAX, since, login],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;

            if last.is_some_and(|(kind, _)| kind == "WATCH_STARTED") {
                *watched.entry(login.clone()).or_insert(0) += until - since;
            }
        }

        Ok(watched)
    }

    pub fn run_start(&self) -> Result<RunStart> {
        Ok(RunStart::read(&self.lock())?)
    }

    // ! Long on a large journal the first time: never on an async thread.
    pub fn close_left_open(&self, run: &RunStart) -> Result<usize> {
        let after = self
            .get_setting(WATCHES_CLOSED_KEY)?
            .and_then(|line| line.parse().ok())
            .unwrap_or(0);
        let closed = watches::close_left_open(self, run, after)?;

        self.set_setting(WATCHES_CLOSED_KEY, &run.line().to_string())?;

        Ok(closed)
    }

    // ! The milliseconds are summed before they become minutes.
    pub fn watch_minutes_by_streamer(
        &self,
        filter: &HistoryStatsFilter,
    ) -> Result<Vec<(String, i64)>> {
        let mut minutes: Vec<(String, i64)> = self
            .watched_millis(filter, &[])?
            .into_iter()
            .map(|(login, millis)| (login, millis / 60_000))
            .collect();
        minutes.sort_by_key(|row| std::cmp::Reverse(row.1));

        Ok(minutes)
    }

    pub fn streamer_predictions_won(
        &self,
        filter: &HistoryStatsFilter,
    ) -> Result<Vec<(String, u32)>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind = 'PREDICTION_RESULT'".to_owned(),
            "json_extract(h.context, '$.bet_result') = 'WIN'".to_owned(),
            "json_extract(h.context, '$.channel') IS NOT NULL".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT json_extract(h.context, '$.channel'), COUNT(*)
             FROM history h
             WHERE {}
             GROUP BY 1
             ORDER BY 2 DESC",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<(String, u32)> = statement
            .query_map(named.as_slice(), |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;

        Ok(rows)
    }

    pub fn predictions_won_total(&self, filter: &HistoryStatsFilter) -> Result<u32> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut conditions = vec![
            "h.kind = 'PREDICTION_RESULT'".to_owned(),
            "json_extract(h.context, '$.bet_result') = 'WIN'".to_owned(),
            "h.at >= :since".to_owned(),
            "h.at < :until".to_owned(),
        ];

        if let Some(param) = &account_param {
            conditions.push(param.condition("h."));
        }

        let sql = format!(
            "SELECT COUNT(*) FROM history h WHERE {}",
            conditions.join(" AND ")
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        Ok(statement.query_row(named.as_slice(), |row| row.get(0))?)
    }

    // ! What a day comes to. `running` names the channels being watched now, by account.
    pub fn day_figures(
        &self,
        filter: &HistoryStatsFilter,
        running: &[(String, String)],
    ) -> Result<DayFigures> {
        let watched: i64 = self.watched_millis(filter, running)?.values().sum();
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut statement = connection
            .prepare(&day_sql(
                "h.kind,
                 COUNT(*),
                 SUM(COALESCE(json_extract(h.context, '$.earned'), 0)),
                 SUM(json_extract(h.context, '$.bet_result') = 'WIN'),
                 SUM(json_extract(h.context, '$.bet_result') = 'LOSE')",
                &DAY_KINDS,
                account_param.as_ref(),
                "GROUP BY h.kind",
            ))
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let mut figures = DayFigures {
            minutes: watched / 60_000,
            ..DayFigures::default()
        };
        let mut rows = statement.query(named.as_slice())?;

        while let Some(row) = rows.next()? {
            let kind: String = row.get(0)?;

            match EventKind::from_name(&kind) {
                Some(EventKind::PointsEarned) => figures.points = row.get(2)?,
                Some(EventKind::PredictionResult) => {
                    figures.bets_won = row.get::<_, Option<u32>>(3)?.unwrap_or(0);
                    figures.bets_lost = row.get::<_, Option<u32>>(4)?.unwrap_or(0);
                }
                Some(EventKind::DropClaimed) => figures.drops = row.get(1)?,
                _ => {}
            }
        }

        Ok(figures)
    }

    // ! The latest first.
    pub fn day_events(
        &self,
        filter: &HistoryStatsFilter,
        kinds: &[EventKind],
        limit: usize,
    ) -> Result<Vec<MinerEvent>> {
        let connection = self.lock();
        let account_param = filter.account_ids.map(AccountIds::new);
        let mut statement = connection
            .prepare(&day_sql(
                "h.id, h.account_id, h.at, h.kind, h.title, h.detail, h.context, ''",
                kinds,
                account_param.as_ref(),
                "ORDER BY h.id DESC LIMIT :limit",
            ))
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let limit = limit as i64;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> =
            vec![(":since", &since), (":until", &until), (":limit", &limit)];

        if let Some(param) = &account_param {
            param.bind(&mut named);
        }

        let rows: Vec<HistoryRow> = statement
            .query_map(named.as_slice(), HistoryRow::read)?
            .collect::<rusqlite::Result<_>>()?;

        Ok(readable(rows))
    }

    // ! One account, one streamer: every balance-affecting or annotated kind
    // the curve plots, in order, reusing `MinerEvent` parsing as-is.
    pub fn balance_curve(&self, filter: &HistoryCurveFilter) -> Result<Vec<MinerEvent>> {
        let connection = self.lock();
        let sql = "SELECT h.id, h.account_id, h.at, h.kind, h.title, h.detail, h.context,
                          COALESCE(a.login, '')
                   FROM history h LEFT JOIN account a ON a.id = h.account_id
                   WHERE h.account_id = :account_id
                     AND json_extract(h.context, '$.channel') = :channel
                     AND h.kind IN ('POINTS_EARNED', 'POINTS_SPENT', 'STREAM_ONLINE', 'STREAM_OFFLINE',
                                    'PREDICTION_PLACED', 'PREDICTION_RESULT')
                     AND h.at >= :since AND h.at < :until
                   ORDER BY h.at ASC, h.id ASC";
        let mut statement = connection
            .prepare(sql)
            .map_err(|error| foreign_data("the history table", error))?;
        let since = filter.since.as_millisecond();
        let until = filter.until.as_millisecond();
        let named: Vec<(&str, &dyn rusqlite::ToSql)> = vec![
            (":account_id", &filter.account_id),
            (":channel", &filter.channel),
            (":since", &since),
            (":until", &until),
        ];

        let rows: Vec<HistoryRow> = statement
            .query_map(named.as_slice(), HistoryRow::read)?
            .collect::<rusqlite::Result<_>>()?;

        Ok(readable(rows))
    }

    pub fn prune_history(&self, cutoff: Timestamp) -> Result<usize> {
        self.delete_in_batches(
            "DELETE FROM history WHERE id IN (SELECT id FROM history WHERE at < ?1 LIMIT ?2)",
            &cutoff.as_millisecond(),
            &[],
        )
    }
}
