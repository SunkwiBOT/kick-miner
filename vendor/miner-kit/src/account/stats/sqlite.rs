use std::borrow::Cow;
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::Timestamp;
use rusqlite::{params, Connection, Row};

use super::{
    DropClaim, PendingRow, Platform, QueueError, StatsKind, StatsQueue, StatsRow,
    MAX_MINUTES_PER_HOUR, MAX_POINTS_EARNED_PER_HOUR,
};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS miner_kit_stats_hours (
    platform TEXT NOT NULL,
    platform_account_id TEXT NOT NULL,
    platform_login TEXT NOT NULL,
    hour INTEGER NOT NULL,
    kind TEXT NOT NULL,
    category_id TEXT,
    category_name TEXT,
    channel_id TEXT NOT NULL,
    channel_login TEXT NOT NULL,
    minutes INTEGER NOT NULL,
    points_earned INTEGER NOT NULL,
    revision INTEGER NOT NULL,
    sent_revision INTEGER NOT NULL,
    owner TEXT NOT NULL,
    PRIMARY KEY (platform, platform_account_id, hour, kind, channel_id)
);
CREATE INDEX IF NOT EXISTS miner_kit_stats_hours_pending
    ON miner_kit_stats_hours (hour) WHERE revision > sent_revision;
CREATE TABLE IF NOT EXISTS miner_kit_drop_claims (
    platform TEXT NOT NULL,
    platform_account_id TEXT NOT NULL,
    drop_id TEXT NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL,
    claimed_at INTEGER NOT NULL,
    sent INTEGER NOT NULL,
    owner TEXT NOT NULL,
    PRIMARY KEY (platform_account_id, drop_id)
);
";

// ! A claim another sign-in queued is taken over as a new, unsent one:
// the next owner never inherits its `sent` state.
const ADD_CLAIM: &str = "
INSERT INTO miner_kit_drop_claims (platform, platform_account_id, drop_id, campaign_id, name, claimed_at, sent, owner)
VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)
ON CONFLICT (platform_account_id, drop_id) DO UPDATE SET
    platform = excluded.platform,
    campaign_id = excluded.campaign_id,
    name = excluded.name,
    claimed_at = excluded.claimed_at,
    sent = 0,
    owner = excluded.owner
WHERE owner <> excluded.owner
";

const PENDING_CLAIMS: &str = "
SELECT platform, platform_account_id, campaign_id, drop_id, name, claimed_at
FROM miner_kit_drop_claims
WHERE sent = 0 AND owner = ?1
ORDER BY claimed_at, rowid
LIMIT ?2
";

const MARK_CLAIM_SENT: &str = "
UPDATE miner_kit_drop_claims SET sent = 1
WHERE owner = ?1 AND platform_account_id = ?2 AND drop_id = ?3
";

// ! A row another sign-in left starts over for the new owner: nothing it
// counted is summed into the new one, and its acknowledgements no longer
// apply. The revision still grows, so a late acknowledgement can never
// reach the new row's. A channel the account's hour does not name yet is
// left out once it names `MAX_MINUTES_PER_HOUR` channels.
const ADD: &str = "
INSERT INTO miner_kit_stats_hours (
    platform, platform_account_id, platform_login, hour, kind, category_id, category_name,
    channel_id, channel_login, minutes, points_earned, revision, sent_revision, owner
)
SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, MIN(?10, ?12), MIN(?11, ?13), 1, 0, ?14
WHERE EXISTS (
    SELECT 1 FROM miner_kit_stats_hours
    WHERE platform = ?1 AND platform_account_id = ?2 AND hour = ?4 AND channel_id = ?8
) OR (
    SELECT COUNT(DISTINCT channel_id) FROM miner_kit_stats_hours
    WHERE platform = ?1 AND platform_account_id = ?2 AND hour = ?4
) < ?12
ON CONFLICT (platform, platform_account_id, hour, kind, channel_id) DO UPDATE SET
    platform_login = excluded.platform_login,
    category_id = excluded.category_id,
    category_name = excluded.category_name,
    channel_login = excluded.channel_login,
    minutes = CASE WHEN owner = excluded.owner
        THEN MIN(minutes + excluded.minutes, ?12) ELSE excluded.minutes END,
    points_earned = CASE WHEN owner = excluded.owner
        THEN MIN(points_earned + excluded.points_earned, ?13) ELSE excluded.points_earned END,
    revision = revision + 1,
    sent_revision = CASE WHEN owner = excluded.owner THEN sent_revision ELSE 0 END,
    owner = excluded.owner
";

const PENDING: &str = "
SELECT platform, platform_account_id, platform_login, hour, kind, category_id, category_name,
    channel_id, channel_login, minutes, points_earned, revision
FROM miner_kit_stats_hours
WHERE revision > sent_revision AND owner = ?1
ORDER BY hour, rowid
LIMIT ?2
";

const MARK_SENT: &str = "
UPDATE miner_kit_stats_hours SET sent_revision = ?7
WHERE owner = ?1 AND platform = ?2 AND platform_account_id = ?3 AND hour = ?4 AND kind = ?5
    AND channel_id = ?6 AND sent_revision < ?7
";

const QUEUED_ACCOUNTS: &str = "
SELECT platform, platform_account_id FROM miner_kit_stats_hours
UNION
SELECT platform, platform_account_id FROM miner_kit_drop_claims
";

pub struct SqliteStatsQueue {
    connection: Mutex<Connection>,
}

impl SqliteStatsQueue {
    pub fn new(connection: Connection) -> Result<Self, QueueError> {
        connection.execute_batch(SCHEMA)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl StatsQueue for SqliteStatsQueue {
    fn add(&self, owner: &str, row: &StatsRow<'_>) -> Result<bool, QueueError> {
        let changed = self.connection().prepare_cached(ADD)?.execute(params![
            row.platform.as_str(),
            row.platform_account_id,
            row.platform_login,
            row.hour.as_second(),
            row.kind.as_str(),
            row.category_id,
            row.category_name,
            row.channel_id,
            row.channel_login,
            row.minutes,
            row.points_earned,
            MAX_MINUTES_PER_HOUR,
            MAX_POINTS_EARNED_PER_HOUR,
            owner,
        ])?;

        Ok(changed > 0)
    }

    fn pending(&self, owner: &str, limit: usize) -> Result<Vec<PendingRow>, QueueError> {
        let connection = self.connection();
        let mut statement = connection.prepare_cached(PENDING)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = statement.query_map(params![owner, limit], read_pending)?;

        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn mark_sent(&self, owner: &str, rows: &[PendingRow]) -> Result<(), QueueError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;

        {
            let mut statement = transaction.prepare_cached(MARK_SENT)?;

            for pending in rows {
                let row = &pending.row;

                statement.execute(params![
                    owner,
                    row.platform.as_str(),
                    row.platform_account_id,
                    row.hour.as_second(),
                    row.kind.as_str(),
                    row.channel_id,
                    pending.revision,
                ])?;
            }
        }

        transaction.commit()?;

        Ok(())
    }

    fn add_claim(&self, owner: &str, claim: &DropClaim<'_>) -> Result<(), QueueError> {
        self.connection()
            .prepare_cached(ADD_CLAIM)?
            .execute(params![
                claim.platform.as_str(),
                claim.platform_account_id,
                claim.drop_id,
                claim.campaign_id,
                claim.name,
                claim.claimed_at.as_second(),
                owner,
            ])?;

        Ok(())
    }

    fn pending_claims(
        &self,
        owner: &str,
        limit: usize,
    ) -> Result<Vec<DropClaim<'static>>, QueueError> {
        let connection = self.connection();
        let mut statement = connection.prepare_cached(PENDING_CLAIMS)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let claims = statement.query_map(params![owner, limit], read_claim)?;

        Ok(claims.collect::<Result<_, _>>()?)
    }

    fn mark_claims_sent(&self, owner: &str, claims: &[DropClaim<'_>]) -> Result<(), QueueError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;

        {
            let mut statement = transaction.prepare_cached(MARK_CLAIM_SENT)?;

            for claim in claims {
                statement.execute(params![owner, claim.platform_account_id, claim.drop_id])?;
            }
        }

        transaction.commit()?;

        Ok(())
    }

    fn drop_before(&self, at: Timestamp) -> Result<usize, QueueError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let hours = transaction.execute(
            "DELETE FROM miner_kit_stats_hours WHERE hour < ?1",
            [at.as_second()],
        )?;
        let claims = transaction.execute(
            "DELETE FROM miner_kit_drop_claims WHERE claimed_at < ?1",
            [at.as_second()],
        )?;

        transaction.commit()?;

        Ok(hours + claims)
    }

    fn retain(&self, owner: &str, synced: &[(Platform, &str)]) -> Result<usize, QueueError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let mut removed = transaction.execute(
            "DELETE FROM miner_kit_stats_hours WHERE owner <> ?1",
            [owner],
        )?;

        removed += transaction.execute(
            "DELETE FROM miner_kit_drop_claims WHERE owner <> ?1",
            [owner],
        )?;

        let queued = transaction
            .prepare(QUEUED_ACCOUNTS)?
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for (platform, account) in queued {
            let kept = synced
                .iter()
                .any(|(allowed, id)| allowed.as_str() == platform && *id == account);

            if kept {
                continue;
            }

            for table in ["miner_kit_stats_hours", "miner_kit_drop_claims"] {
                removed += transaction.execute(
                    &format!(
                        "DELETE FROM {table} WHERE platform = ?1 AND platform_account_id = ?2"
                    ),
                    [&platform, &account],
                )?;
            }
        }

        transaction.commit()?;

        Ok(removed)
    }

    fn clear(&self) -> Result<(), QueueError> {
        self.connection().execute_batch(
            "DELETE FROM miner_kit_stats_hours; DELETE FROM miner_kit_drop_claims;",
        )?;

        Ok(())
    }
}

fn read_pending(row: &Row<'_>) -> rusqlite::Result<PendingRow> {
    let platform: String = row.get(0)?;
    let kind: String = row.get(4)?;
    let hour: i64 = row.get(3)?;

    Ok(PendingRow {
        row: StatsRow {
            platform: Platform::parse(&platform).ok_or_else(|| invalid(0, "platform"))?,
            platform_account_id: Cow::Owned(row.get(1)?),
            platform_login: Cow::Owned(row.get(2)?),
            hour: Timestamp::from_second(hour).map_err(|_| invalid(3, "hour"))?,
            kind: StatsKind::parse(&kind).ok_or_else(|| invalid(4, "kind"))?,
            category_id: row.get::<_, Option<String>>(5)?.map(Cow::Owned),
            category_name: row.get::<_, Option<String>>(6)?.map(Cow::Owned),
            channel_id: Cow::Owned(row.get(7)?),
            channel_login: Cow::Owned(row.get(8)?),
            minutes: row.get(9)?,
            points_earned: row.get(10)?,
        },
        revision: row.get(11)?,
    })
}

fn read_claim(row: &Row<'_>) -> rusqlite::Result<DropClaim<'static>> {
    let platform: String = row.get(0)?;
    let claimed_at: i64 = row.get(5)?;

    Ok(DropClaim {
        platform: Platform::parse(&platform).ok_or_else(|| invalid(0, "platform"))?,
        platform_account_id: Cow::Owned(row.get(1)?),
        campaign_id: Cow::Owned(row.get(2)?),
        drop_id: Cow::Owned(row.get(3)?),
        name: Cow::Owned(row.get(4)?),
        claimed_at: Timestamp::from_second(claimed_at).map_err(|_| invalid(5, "claimed_at"))?,
    })
}

fn invalid(column: usize, name: &str) -> rusqlite::Error {
    rusqlite::Error::InvalidColumnType(column, name.to_owned(), rusqlite::types::Type::Text)
}
