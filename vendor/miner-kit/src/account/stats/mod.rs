mod sqlite;

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use bytes::Bytes;
use jiff::{SignedDuration, Timestamp};
use reqwest::{Method, Response, StatusCode};
use serde::{Deserialize, Serialize, Serializer};
use tokio_util::sync::CancellationToken;

use super::error::retry_after_within;
use super::status::{Detail, StatusSource, MAX_BACKOFF};
use super::{Error, Session, SYNC_INTERVAL};
use crate::sync::{read_locked, write_locked};

pub use sqlite::SqliteStatsQueue;

pub const STATS_PATH: &str = "me/stats";

// ! The API takes one batch per 5 minutes per installation: the soonest a
// next batch leaves, and how often `Stats::run` looks for a full one.
pub const BATCH_SPACING: Duration = Duration::from_secs(5 * 60);

pub const RETENTION: SignedDuration = SignedDuration::from_hours(48);
pub const MAX_BATCH_ROWS: usize = 500;
pub const MAX_BATCH_BYTES: usize = 256 * 1024;
pub const MAX_BATCH_CLAIMS: usize = 100;
pub const MAX_ID_LENGTH: usize = 64;
pub const MAX_LOGIN_LENGTH: usize = 25;
pub const MAX_NAME_LENGTH: usize = 100;
pub const MAX_MINUTES_PER_HOUR: u8 = 60;
pub const MAX_POINTS_EARNED_PER_HOUR: u32 = 1_000_000;

const HOUR_SECONDS: i64 = 3600;
const HOURS_PREFIX: &[u8] = b"{\"hours\":[";
const CLAIMS_PREFIX: &[u8] = b"],\"claims\":[";
const BATCH_SUFFIX: &[u8] = b"]}";

pub type QueueError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Twitch,
    Kick,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Twitch => "TWITCH",
            Self::Kick => "KICK",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Twitch, Self::Kick]
            .into_iter()
            .find(|platform| platform.as_str() == value)
    }
}

impl Serialize for Platform {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatsKind {
    Drops,
    Points,
}

impl StatsKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drops => "DROPS",
            Self::Points => "POINTS",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Drops, Self::Points]
            .into_iter()
            .find(|kind| kind.as_str() == value)
    }
}

impl Serialize for StatsKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsEntry {
    pub platform: Platform,
    pub platform_account_id: String,
    pub platform_login: String,
    pub at: Timestamp,
    pub kind: StatsKind,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub channel_id: String,
    pub channel_login: String,
    pub minutes: u8,
    pub points_earned: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsRow<'a> {
    pub platform: Platform,
    pub platform_account_id: Cow<'a, str>,
    pub platform_login: Cow<'a, str>,
    pub hour: Timestamp,
    pub kind: StatsKind,
    pub category_id: Option<Cow<'a, str>>,
    pub category_name: Option<Cow<'a, str>>,
    pub channel_id: Cow<'a, str>,
    pub channel_login: Cow<'a, str>,
    pub minutes: u8,
    pub points_earned: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimEntry {
    pub platform: Platform,
    pub platform_account_id: String,
    pub campaign_id: String,
    pub drop_id: String,
    pub name: String,
    pub claimed_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DropClaim<'a> {
    pub platform: Platform,
    pub platform_account_id: Cow<'a, str>,
    pub campaign_id: Cow<'a, str>,
    pub drop_id: Cow<'a, str>,
    pub name: Cow<'a, str>,
    pub claimed_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRow {
    pub row: StatsRow<'static>,
    pub revision: i64,
}

// ! Every row and claim belongs to the sign-in (`owner`) it was recorded
// under; only the owner's own ever leave or are acknowledged. `add` sums
// `minutes` and `points_earned` into the row of (platform, account, hour,
// kind, channel), saturating at `MAX_MINUTES_PER_HOUR` and
// `MAX_POINTS_EARNED_PER_HOUR`, keeps the latest logins and category, and
// bumps the row's revision; a row another owner left starts over. It
// leaves out, and answers `false` for, a channel new to an account's hour
// that already names `MAX_MINUTES_PER_HOUR` (the API's cap: one channel a
// minute). `pending`
// lists the owner's rows whose revision was not sent yet, oldest hour
// first; `mark_sent` records the revision each one was sent at, so a row
// changed during the request stays pending.
// `add_claim` ignores a claim the same owner already queued for the same
// (account, drop), sent or not, until `drop_before` removes it.
// `drop_before` removes hours and claims older than its argument. `retain`
// removes every row of another owner, and of an account missing from
// `synced`.
pub trait StatsQueue: Send + Sync {
    fn add(&self, owner: &str, row: &StatsRow<'_>) -> Result<bool, QueueError>;
    fn pending(&self, owner: &str, limit: usize) -> Result<Vec<PendingRow>, QueueError>;
    fn mark_sent(&self, owner: &str, rows: &[PendingRow]) -> Result<(), QueueError>;
    fn add_claim(&self, owner: &str, claim: &DropClaim<'_>) -> Result<(), QueueError>;
    fn pending_claims(
        &self,
        owner: &str,
        limit: usize,
    ) -> Result<Vec<DropClaim<'static>>, QueueError>;
    fn mark_claims_sent(&self, owner: &str, claims: &[DropClaim<'_>]) -> Result<(), QueueError>;
    fn drop_before(&self, at: Timestamp) -> Result<usize, QueueError>;
    fn retain(&self, owner: &str, synced: &[(Platform, &str)]) -> Result<usize, QueueError>;
    fn clear(&self) -> Result<(), QueueError>;
}

// ! The sign-in the stats are recorded for: a random id made at each
// sign-in and forgotten at its end (sign-out, revocation). Nothing is
// recorded without one, and what one sign-in recorded never leaves under
// the next one's tokens.
#[derive(Clone, Default)]
pub struct StatsOwner(Arc<RwLock<Option<Arc<str>>>>);

impl StatsOwner {
    pub fn new(current: Option<String>) -> Self {
        Self(Arc::new(RwLock::new(current.map(Arc::from))))
    }

    pub fn current(&self) -> Option<Arc<str>> {
        read_locked(&self.0).clone()
    }

    pub fn set(&self, owner: Option<String>) {
        *write_locked(&self.0) = owner.map(Arc::from);
    }

    // ! Forgets `owner` only if it is still the current one.
    pub fn clear_if(&self, owner: &str) -> bool {
        let mut current = write_locked(&self.0);

        if current.as_deref() != Some(owner) {
            return false;
        }

        *current = None;

        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchReport {
    pub hours: usize,
    pub claims: usize,
    pub more_pending: bool,
}

// ! `sending` keeps one batch or deletion at a time: a deletion never
// lands between a batch's read and its acknowledgement, and no batch read
// before it leaves after it. `refused` holds whether the last batch was
// refused as invalid.
#[derive(Clone)]
pub struct Stats {
    session: Session,
    queue: Arc<dyn StatsQueue>,
    owner: StatsOwner,
    accounts: Arc<dyn StatusSource>,
    sending: Arc<tokio::sync::Mutex<()>>,
    refused: Arc<AtomicBool>,
}

impl Stats {
    pub fn new(
        session: Session,
        queue: Arc<dyn StatsQueue>,
        owner: StatsOwner,
        accounts: Arc<dyn StatusSource>,
    ) -> Self {
        Self {
            session,
            queue,
            owner,
            accounts,
            sending: Arc::default(),
            refused: Arc::default(),
        }
    }

    // ! Signed out, nothing is recorded: no sign-in owns it.
    pub fn record(&self, entry: &StatsEntry) -> Result<(), Error> {
        let Some(owner) = self.owner.current() else {
            return Ok(());
        };

        let hour = hour_within_retention(entry.at, "at")?;

        if entry.minutes > MAX_MINUTES_PER_HOUR {
            return Err(Error::InvalidStatsEntry { field: "minutes" });
        }

        let row = StatsRow {
            platform: entry.platform,
            platform_account_id: id(&entry.platform_account_id, "platform_account_id")?,
            platform_login: text(&entry.platform_login, MAX_LOGIN_LENGTH, "platform_login")?,
            hour,
            kind: entry.kind,
            category_id: entry
                .category_id
                .as_deref()
                .map(|value| id(value, "category_id"))
                .transpose()?,
            category_name: entry
                .category_name
                .as_deref()
                .map(|value| text(value, MAX_NAME_LENGTH, "category_name"))
                .transpose()?,
            channel_id: id(&entry.channel_id, "channel_id")?,
            channel_login: text(&entry.channel_login, MAX_LOGIN_LENGTH, "channel_login")?,
            minutes: entry.minutes,
            points_earned: entry.points_earned.min(MAX_POINTS_EARNED_PER_HOUR),
        };

        if self.queue.add(&owner, &row).map_err(Error::StatsQueue)? {
            Ok(())
        } else {
            Err(Error::InvalidStatsEntry {
                field: "channel_id",
            })
        }
    }

    pub fn record_claim(&self, entry: &ClaimEntry) -> Result<(), Error> {
        let Some(owner) = self.owner.current() else {
            return Ok(());
        };

        hour_within_retention(entry.claimed_at, "claimed_at")?;

        let claim = DropClaim {
            platform: entry.platform,
            platform_account_id: id(&entry.platform_account_id, "platform_account_id")?,
            campaign_id: id(&entry.campaign_id, "campaign_id")?,
            drop_id: id(&entry.drop_id, "drop_id")?,
            name: text(&entry.name, MAX_NAME_LENGTH, "name")?,
            // ! SQLite keeps whole seconds: the queued claim and the sent one stay identical.
            claimed_at: Timestamp::from_second(entry.claimed_at.as_second())
                .expect("a whole second of a valid timestamp is valid"),
        };

        self.queue
            .add_claim(&owner, &claim)
            .map_err(Error::StatsQueue)
    }

    // ! Whether what the current sign-in queued fills a batch (its rows,
    // claims or bytes): it leaves without waiting for `SYNC_INTERVAL`.
    pub fn batch_full(&self) -> Result<bool, Error> {
        let Some(owner) = self.owner.current() else {
            return Ok(false);
        };
        let rows = self
            .queue
            .pending(&owner, MAX_BATCH_ROWS + 1)
            .map_err(Error::StatsQueue)?;
        let claims = self
            .queue
            .pending_claims(&owner, MAX_BATCH_CLAIMS + 1)
            .map_err(Error::StatsQueue)?;
        let batch = encode_batch(&rows, &claims);

        Ok(batch.hours >= MAX_BATCH_ROWS
            || batch.claims >= MAX_BATCH_CLAIMS
            || batch.hours < rows.len()
            || batch.claims < claims.len())
    }

    // ! Only what the current sign-in recorded, for the accounts still in
    // the app with sync on; the rest is dropped before it could leave. An
    // unreadable account list sends nothing. A batch the API refuses as
    // invalid (`400`) naming one of its hours or claims (`field`) loses
    // that item alone, and the rest leaves at once. Refused without one (an
    // older API), it is tried once more at the next interval, a miner clock
    // off by more than the API tolerates healing meanwhile; refused again,
    // its hours and claims are dropped, never resent, and the rest goes on.
    pub async fn send_batch(&self) -> Result<BatchReport, Error> {
        let _sending = self.sending.lock().await;

        self.queue
            .drop_before(oldest_kept_hour(hour_of(Timestamp::now())))
            .map_err(Error::StatsQueue)?;

        let owner = self.owner.current().ok_or(Error::SignedOut)?;
        let accounts = self
            .accounts
            .accounts(Detail::Status)
            .await
            .map_err(Error::Accounts)?;
        let synced: Vec<(Platform, &str)> = accounts
            .iter()
            .filter(|account| account.sync)
            .map(|account| (account.platform, account.platform_account_id.as_str()))
            .collect();

        self.queue
            .retain(&owner, &synced)
            .map_err(Error::StatsQueue)?;

        // ! Each pass sends a batch or drops one of its items: it ends.
        loop {
            let rows = self
                .queue
                .pending(&owner, MAX_BATCH_ROWS + 1)
                .map_err(Error::StatsQueue)?;
            let claims = self
                .queue
                .pending_claims(&owner, MAX_BATCH_CLAIMS + 1)
                .map_err(Error::StatsQueue)?;
            let batch = encode_batch(&rows, &claims);

            if batch.hours == 0 && batch.claims == 0 {
                return Ok(BatchReport {
                    hours: 0,
                    claims: 0,
                    more_pending: false,
                });
            }

            let response = self
                .session
                .send_keeping(
                    Method::POST,
                    STATS_PATH,
                    Some(batch.body),
                    Some(StatusCode::BAD_REQUEST),
                )
                .await?;
            let refused = response.status() == StatusCode::BAD_REQUEST;

            if refused {
                match refused_item(response).await {
                    Some((RefusedItem::Hour(index), field)) if index < batch.hours => {
                        self.queue
                            .mark_sent(&owner, &rows[index..=index])
                            .map_err(Error::StatsQueue)?;
                        tracing::warn!(%field, "stats hour dropped: the product API refused it");
                        self.refused.store(false, Ordering::Relaxed);

                        continue;
                    }
                    Some((RefusedItem::Claim(index), field)) if index < batch.claims => {
                        self.queue
                            .mark_claims_sent(&owner, &claims[index..=index])
                            .map_err(Error::StatsQueue)?;
                        tracing::warn!(%field, "stats claim dropped: the product API refused it");
                        self.refused.store(false, Ordering::Relaxed);

                        continue;
                    }
                    _ => {}
                }
            }

            let dropped = refused && self.refused.load(Ordering::Relaxed);

            self.refused.store(refused && !dropped, Ordering::Relaxed);

            if refused && !dropped {
                return Err(Error::Status {
                    status: StatusCode::BAD_REQUEST.as_u16(),
                });
            }

            self.queue
                .mark_sent(&owner, &rows[..batch.hours])
                .map_err(Error::StatsQueue)?;
            self.queue
                .mark_claims_sent(&owner, &claims[..batch.claims])
                .map_err(Error::StatsQueue)?;

            let more_pending = rows.len() > batch.hours || claims.len() > batch.claims;

            if dropped {
                return Err(Error::StatsBatchDropped {
                    hours: batch.hours,
                    claims: batch.claims,
                    more_pending,
                });
            }

            return Ok(BatchReport {
                hours: batch.hours,
                claims: batch.claims,
                more_pending,
            });
        }
    }

    // ! The queue of a sign-in that ended: nothing it recorded leaves.
    pub async fn forget(&self) -> Result<(), Error> {
        let _sending = self.sending.lock().await;

        self.refused.store(false, Ordering::Relaxed);
        self.queue.clear().map_err(Error::StatsQueue)
    }

    // ! A batch every `SYNC_INTERVAL`, a full one as soon as the API takes
    // it (checked every `BATCH_SPACING`, only while the last batch went
    // through: a failure's or a `Retry-After`'s wait holds), and a last one
    // when `cancel` fires.
    pub async fn run(&self, cancel: CancellationToken) {
        let mut due = tokio::time::Instant::now() + SYNC_INTERVAL;
        let mut sent_ok = true;

        loop {
            let check = tokio::time::Instant::now() + BATCH_SPACING;

            tokio::select! {
                () = cancel.cancelled() => break,
                () = tokio::time::sleep_until(due.min(check)) => {}
            }

            if tokio::time::Instant::now() < due && !(sent_ok && self.full_logged()) {
                continue;
            }

            let sent = self.send_batch().await;

            sent_ok = sent.is_ok();
            due = tokio::time::Instant::now() + logged_wait(&sent);
        }

        logged_wait(&self.send_batch().await);
    }

    fn full_logged(&self) -> bool {
        self.batch_full().unwrap_or_else(|error| {
            tracing::warn!(%error, "stats queue unreadable");

            false
        })
    }
}

fn logged_wait(sent: &Result<BatchReport, Error>) -> Duration {
    match sent {
        Err(error @ (Error::SignedOut | Error::Revoked)) => {
            tracing::debug!(%error, "stats kept until the next sign-in");
        }
        Err(error) if error.is_unreachable() => {
            tracing::debug!(%error, "stats kept until the product API answers");
        }
        Err(Error::RateLimited { .. }) | Ok(_) => {}
        Err(error @ Error::StatsBatchDropped { .. }) => {
            tracing::warn!(%error, "stats batch dropped");
        }
        Err(error) => tracing::warn!(%error, "stats batch not sent"),
    }

    wait_after(sent)
}

// ! How long `Stats::run` waits after a batch: the next batch soon while
// rows remain, a server's `Retry-After` within bounds, else the usual
// interval.
pub fn wait_after(sent: &Result<BatchReport, Error>) -> Duration {
    match sent {
        Ok(report) if report.more_pending => BATCH_SPACING,
        Err(Error::StatsBatchDropped { more_pending, .. }) if *more_pending => BATCH_SPACING,
        Err(Error::RateLimited { retry_after }) => {
            retry_after_within(*retry_after, BATCH_SPACING, MAX_BACKOFF, BATCH_SPACING)
        }
        _ => SYNC_INTERVAL,
    }
}

enum RefusedItem {
    Hour(usize),
    Claim(usize),
}

#[derive(Deserialize)]
struct Refusal {
    field: Option<String>,
}

// ! The hour or claim a `400` names by its path in the batch
// (`hours[12].channelId`, `claims[0].claimedAt`), with that path; none
// from an older API, which names nothing.
async fn refused_item(response: Response) -> Option<(RefusedItem, String)> {
    let body = response.bytes().await.ok()?;
    let field = serde_json::from_slice::<Refusal>(&body).ok()?.field?;
    let (item, rest): (fn(usize) -> RefusedItem, &str) = match field.strip_prefix("hours[") {
        Some(rest) => (RefusedItem::Hour, rest),
        None => (RefusedItem::Claim, field.strip_prefix("claims[")?),
    };
    let index = rest.split_once(']')?.0.parse().ok()?;

    Some((item(index), field))
}

fn hour_of(at: Timestamp) -> Timestamp {
    Timestamp::from_second(at.as_second().div_euclid(HOUR_SECONDS) * HOUR_SECONDS)
        .expect("an hour start is within the timestamp range")
}

fn oldest_kept_hour(current_hour: Timestamp) -> Timestamp {
    current_hour
        .saturating_sub(RETENTION)
        .expect("the retention is a fixed span")
}

fn hour_within_retention(at: Timestamp, field: &'static str) -> Result<Timestamp, Error> {
    let current_hour = hour_of(Timestamp::now());
    let hour = hour_of(at);

    if hour > current_hour || hour < oldest_kept_hour(current_hour) {
        return Err(Error::InvalidStatsEntry { field });
    }

    Ok(hour)
}

// ! The API measures strings in UTF-16 code units (JavaScript `length`).
pub(crate) fn utf16_prefix(value: &str, max: usize) -> &str {
    let mut units = 0;

    for (index, character) in value.char_indices() {
        units += character.len_utf16();

        if units > max {
            return &value[..index];
        }
    }

    value
}

fn id<'a>(value: &'a str, field: &'static str) -> Result<Cow<'a, str>, Error> {
    if value.is_empty() || utf16_prefix(value, MAX_ID_LENGTH).len() < value.len() {
        return Err(Error::InvalidStatsEntry { field });
    }

    Ok(Cow::Borrowed(value))
}

fn text<'a>(value: &'a str, max: usize, field: &'static str) -> Result<Cow<'a, str>, Error> {
    let kept = utf16_prefix(value.trim(), max);

    if kept.is_empty() {
        return Err(Error::InvalidStatsEntry { field });
    }

    Ok(Cow::Borrowed(kept))
}

struct EncodedBatch {
    body: Bytes,
    hours: usize,
    claims: usize,
}

// ! Claims are budgeted first: at most `MAX_BATCH_CLAIMS` small items, they
// would otherwise wait behind a long offline backlog of hours.
fn encode_batch(rows: &[PendingRow], claims: &[DropClaim<'_>]) -> EncodedBatch {
    let mut budget =
        MAX_BATCH_BYTES - HOURS_PREFIX.len() - CLAIMS_PREFIX.len() - BATCH_SUFFIX.len();
    let mut encoded_claims = Vec::new();
    let claims = append_list(
        &mut encoded_claims,
        claims.iter().take(MAX_BATCH_CLAIMS),
        &mut budget,
    );
    let mut body = Vec::new();

    body.extend_from_slice(HOURS_PREFIX);

    let hours = append_list(
        &mut body,
        rows.iter().take(MAX_BATCH_ROWS).map(|pending| &pending.row),
        &mut budget,
    );

    body.extend_from_slice(CLAIMS_PREFIX);
    body.extend_from_slice(&encoded_claims);
    body.extend_from_slice(BATCH_SUFFIX);

    EncodedBatch {
        body: Bytes::from(body),
        hours,
        claims,
    }
}

fn append_list<'a, T: Serialize + 'a>(
    out: &mut Vec<u8>,
    items: impl Iterator<Item = &'a T>,
    budget: &mut usize,
) -> usize {
    let mut encoded = Vec::new();
    let mut count = 0;

    for item in items {
        encoded.clear();
        serde_json::to_writer(&mut encoded, item).expect("a stats item always serializes");

        let needed = encoded.len() + usize::from(count > 0);

        if needed > *budget {
            break;
        }

        if count > 0 {
            out.push(b',');
        }

        out.extend_from_slice(&encoded);
        *budget -= needed;
        count += 1;
    }

    count
}
