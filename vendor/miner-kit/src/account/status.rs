// ! The live status of an installation and its accounts (`PUT /me/miner-status`,
// version 3 of its JSON shape): sent every `SYNC_INTERVAL` while the app
// is linked to the product API, from its own task, so farming never waits for
// it. An account with sync off is listed by id and login only. It carries the
// site events queued since the last report (`site_events`), the name the user
// gave the installation until the API has it (`miner_name`), and leaves sooner
// when one is waiting, the app asks for one (`SiteEvents::wake`) or an account
// turns to an error, a warning or a pause, or meets a new problem. Each answered
// report is followed by the sheets of its synced accounts (`sheet`).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use jiff::tz::Offset;
use jiff::Timestamp;
use reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize, Serializer};
use tokio::sync::{watch, Notify};
use tokio_util::sync::CancellationToken;

use super::api::read_json;
use super::error::retry_after_within;
use super::miner_name::{MinerName, NameAnswer, NameChange};
use super::sheet::{
    encode_batch, encode_sheet, AccountSheet, EncodedSheet, ProblemKey, DETAIL_PATH,
};
use super::site_events::{SiteEvent, SiteEvents};
use super::stats::{utf16_prefix, Platform, MAX_ID_LENGTH, MAX_LOGIN_LENGTH, MAX_NAME_LENGTH};
use super::{ConnectionState, Error, Session, SYNC_INTERVAL};
use crate::sync::{locked, sleep_until_some};

pub const STATUS_VERSION: u8 = 3;
pub const STATUS_PATH: &str = "me/miner-status";

// ! The API takes one running report per minute per installation: a queued
// event leaves with the first report this allows.
pub const MIN_SEND_GAP: Duration = Duration::from_secs(60);

// ! The first report waits for the accounts to pick their channels.
pub const FIRST_SEND_DELAY: Duration = Duration::from_secs(30);

// ! A failed report is retried within one interval at most: the API reads an
// installation silent one interval plus 15 minutes as offline.
pub const MAX_BACKOFF: Duration = SYNC_INTERVAL;
pub const MAX_STATUS_ACCOUNTS: usize = 200;
pub const MAX_STATUS_BYTES: usize = 128 * 1024;
pub const MAX_VERSION_LENGTH: usize = 32;
pub const MAX_PROGRESS_PERCENT: u8 = 100;

// ! A rate-limited batch waits this long at most, once, before its cycle goes on.
pub const MAX_SHEETS_RETRY_AFTER: Duration = Duration::from_secs(60);

// ! How long changes in the app gather before they are read for an early report.
pub const CHANGE_CHECK_DELAY: Duration = Duration::from_secs(10);

const ACCOUNTS_PREFIX: &[u8] = b",\"accounts\":[";
const REPORT_SUFFIX: &[u8] = b"]}";

pub type SourceError = Box<dyn std::error::Error + Send + Sync>;

pub type StatusFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<AccountStatus>, SourceError>> + Send + 'a>>;

// ! What a read of the accounts needs: the status alone, or each synced account's sheet too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Status,
    Sheets,
}

// ! Every account of the installation, in the order the app shows them.
// `drops`, `points`, `detail` and `sheet` are read only for an account with
// `sync` on, `sheet` only for `Detail::Sheets`. An error is never an empty
// installation: nothing is sent on it.
pub trait StatusSource: Send + Sync {
    fn accounts(&self, detail: Detail) -> StatusFuture<'_>;
}

// ! What an account is doing, as its app shows it and its site reads it: an
// error stops it until the user acts, a warning leaves it farming or retried
// on the next pass. Each app decides which of its problems are errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountState {
    Running,
    Starting,
    Idle,
    Paused,
    Error,
    Warning,
}

// ! Why an account is in its state, as the site words it. Each app maps its own pauses and
// problems onto these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StateCode {
    PausedByUser,
    PausedSchedule,
    PausedQuietHours,
    PausedProxyUnreadable,
    SessionExpired,
    IntegrityCheckFailed,
    ProxyUnusable,
    WatchBlocked,
    PlatformUnavailable,
    NetworkError,
    Other,
}

// ! `since` left `None` is dated by the kit from when it first saw the state; `until` is the end
// of a schedule or quiet hours only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateDetail {
    pub code: StateCode,
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
}

impl StateDetail {
    pub fn new(code: StateCode) -> Self {
        Self {
            code,
            since: None,
            until: None,
        }
    }

    // ! Why an account the app shows paused is: the user's own switch first, then a pause for a
    // while, then the quiet hours under way, each of the last two until its end.
    pub fn pause(
        switched_off: bool,
        paused_until: Option<Timestamp>,
        quiet_until: Option<Timestamp>,
    ) -> Option<Self> {
        let (code, until) = if switched_off {
            (StateCode::PausedByUser, None)
        } else if paused_until.is_some() {
            (StateCode::PausedSchedule, paused_until)
        } else if quiet_until.is_some() {
            (StateCode::PausedQuietHours, quiet_until)
        } else {
            return None;
        };

        Some(Self {
            code,
            since: None,
            until,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatus {
    pub platform: Platform,
    pub platform_account_id: String,
    pub platform_login: String,
    pub sync: bool,
    pub state: AccountState,
    pub drops: Option<DropsStatus>,
    pub points: Option<PointsStatus>,
    pub detail: Option<StateDetail>,
    pub sheet: Option<AccountSheet>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropsStatus {
    pub channel_id: String,
    pub channel_login: String,
    pub campaign_id: String,
    pub campaign_name: String,
    pub drop_id: Option<String>,
    pub drop_name: Option<String>,
    pub progress_percent: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointsStatus {
    pub channel_id: String,
    pub channel_login: String,
}

// ! The site's own cross-installation check (`PUT /me/miner-status`'s answer): another
// installation, never named, also reports this account online. Carries no more than the site
// gives: the other installation's identity never reaches this app, let alone its UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElsewhereNotice {
    pub platform_account_id: String,
    pub last_seen_at: Timestamp,
}

#[derive(Deserialize)]
struct StatusResponseElsewhere {
    #[serde(rename = "lastSeenAt")]
    last_seen_at: Timestamp,
}

#[derive(Deserialize)]
struct StatusResponseAccount {
    #[serde(rename = "platformAccountId")]
    platform_account_id: String,
    elsewhere: Option<StatusResponseElsewhere>,
}

#[derive(Deserialize)]
struct StatusResponseMinerStatus {
    accounts: Vec<StatusResponseAccount>,
    #[serde(flatten)]
    name: NameAnswer,
}

// ! Only `minerStatus.accounts[].elsewhere` and the name are read: every other field of the
// site's answer is ignored by serde, never declared here.
#[derive(Deserialize)]
struct StatusResponse {
    #[serde(rename = "minerStatus")]
    miner_status: StatusResponseMinerStatus,
}

fn elsewhere_notices(accounts: Vec<StatusResponseAccount>) -> Vec<ElsewhereNotice> {
    accounts
        .into_iter()
        .filter_map(|account| {
            account.elsewhere.map(|elsewhere| ElsewhereNotice {
                platform_account_id: account.platform_account_id,
                last_seen_at: elsewhere.last_seen_at,
            })
        })
        .collect()
}

// ! The installation's clock: written in UTC unless an offset is given.
#[derive(Debug, Clone, Copy)]
pub(super) struct SentAt {
    pub(super) at: Timestamp,
    pub(super) offset: Offset,
}

impl Serialize for SentAt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.offset == Offset::UTC {
            serializer.collect_str(&self.at)
        } else {
            serializer.collect_str(&self.at.display_with_offset(self.offset))
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportHead<'a> {
    version: u8,
    sent_at: SentAt,
    installation: InstallationStatus<'a>,
    events: Vec<&'a SiteEvent>,
    accounts_total: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallationStatus<'a> {
    online: bool,
    version: &'a str,
    started_at: Timestamp,
    uptime_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<NameReport<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NameReport<'a> {
    value: Option<&'a str>,
    changed_at: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountReport<'a> {
    platform: Platform,
    platform_account_id: &'a str,
    platform_login: &'a str,
    sync: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<AccountState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drops: Option<DropsReport<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    points: Option<PointsReport<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    state_detail: Option<StateDetailReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem_count: Option<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DropsReport<'a> {
    channel_id: &'a str,
    channel_login: &'a str,
    campaign_id: &'a str,
    campaign_name: &'a str,
    drop_id: Option<&'a str>,
    drop_name: Option<&'a str>,
    progress_percent: Option<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PointsReport<'a> {
    channel_id: &'a str,
    channel_login: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateDetailReport {
    code: StateCode,
    since: Option<Timestamp>,
    until: Option<Timestamp>,
}

// ! What the report says of the installation itself. `name` is the rename made in the app that
// the API has not acknowledged yet.
#[derive(Debug, Clone, Copy)]
pub struct ReportInstallation<'a> {
    pub online: bool,
    pub version: &'a str,
    pub started_at: Timestamp,
    pub name: Option<&'a NameChange>,
}

// ! `sheets`: one per account the report lists with sync on and the app gave a sheet for, in its
// order, the batches' content.
#[derive(Debug, Clone)]
pub struct StatusReport {
    pub body: Bytes,
    pub accounts: usize,
    pub sheets: Vec<EncodedSheet>,
}

// ! `now` and `started_at` give the uptime; `online` is false only for the
// last report an app sends as it stops. An event leaves only about an
// account listed with sync on: one with sync off, or no longer in the
// installation, is left out. `offset` only changes how `sentAt` is written.
pub fn encode_report(
    accounts: &[AccountStatus],
    events: &[SiteEvent],
    installation: ReportInstallation<'_>,
    now: Timestamp,
    offset: Offset,
) -> StatusReport {
    let head = ReportHead {
        version: STATUS_VERSION,
        sent_at: SentAt { at: now, offset },
        installation: InstallationStatus {
            online: installation.online,
            version: utf16_prefix(installation.version.trim(), MAX_VERSION_LENGTH),
            started_at: installation.started_at,
            uptime_seconds: u64::try_from(now.duration_since(installation.started_at).as_secs())
                .unwrap_or(0),
            name: installation.name.map(|change| NameReport {
                value: change.value.as_deref(),
                changed_at: change.changed_at,
            }),
        },
        events: events
            .iter()
            .filter(|event| {
                accounts.iter().any(|account| {
                    account.sync
                        && account.platform == event.platform
                        && account.platform_account_id == event.platform_account_id
                })
            })
            .collect(),
        accounts_total: accounts.len(),
    };
    let mut out = serde_json::to_vec(&head).expect("a status head always serializes");

    out.pop();
    out.extend_from_slice(ACCOUNTS_PREFIX);

    let mut budget = MAX_STATUS_BYTES.saturating_sub(out.len() + REPORT_SUFFIX.len());
    let mut kept = 0;
    let mut sheets = Vec::new();

    for account in accounts {
        if kept == MAX_STATUS_ACCOUNTS {
            break;
        }

        let sheet = account
            .sheet
            .as_ref()
            .filter(|_| account.sync && installation.online)
            .and_then(|sheet| {
                encode_sheet(
                    account.platform,
                    &account.platform_account_id,
                    &account.platform_login,
                    sheet,
                )
            });
        let Some(report) = account_report(account, sheet.as_ref()) else {
            continue;
        };
        let encoded = serde_json::to_vec(&report).expect("an account status always serializes");
        let cost = encoded.len() + usize::from(kept > 0);

        if cost > budget {
            break;
        }

        if kept > 0 {
            out.push(b',');
        }

        out.extend_from_slice(&encoded);
        budget -= cost;
        kept += 1;
        sheets.extend(sheet);
    }

    out.extend_from_slice(REPORT_SUFFIX);

    StatusReport {
        body: out.into(),
        accounts: kept,
        sheets,
    }
}

fn account_report<'a>(
    account: &'a AccountStatus,
    sheet: Option<&EncodedSheet>,
) -> Option<AccountReport<'a>> {
    let synced = account.sync.then_some(account);

    Some(AccountReport {
        platform: account.platform,
        platform_account_id: id(&account.platform_account_id)?,
        platform_login: text(&account.platform_login, MAX_LOGIN_LENGTH)?,
        sync: account.sync,
        state: synced.map(|account| account.state),
        drops: synced
            .and_then(|account| account.drops.as_ref())
            .and_then(drops_report),
        points: synced
            .and_then(|account| account.points.as_ref())
            .and_then(points_report),
        state_detail: synced
            .and_then(|account| account.detail.as_ref())
            .map(|detail| StateDetailReport {
                code: detail.code,
                since: detail.since,
                until: detail.until,
            }),
        problem_count: synced.and(sheet).map(|sheet| sheet.problems),
    })
}

fn drops_report(drops: &DropsStatus) -> Option<DropsReport<'_>> {
    Some(DropsReport {
        channel_id: id(&drops.channel_id)?,
        channel_login: text(&drops.channel_login, MAX_LOGIN_LENGTH)?,
        campaign_id: id(&drops.campaign_id)?,
        campaign_name: text(&drops.campaign_name, MAX_NAME_LENGTH)?,
        drop_id: drops.drop_id.as_deref().and_then(id),
        drop_name: drops
            .drop_name
            .as_deref()
            .and_then(|name| text(name, MAX_NAME_LENGTH)),
        progress_percent: drops
            .progress_percent
            .map(|percent| percent.min(MAX_PROGRESS_PERCENT)),
    })
}

fn points_report(points: &PointsStatus) -> Option<PointsReport<'_>> {
    Some(PointsReport {
        channel_id: id(&points.channel_id)?,
        channel_login: text(&points.channel_login, MAX_LOGIN_LENGTH)?,
    })
}

// ! An id is never cut: a longer one would name another object.
pub(super) fn id(value: &str) -> Option<&str> {
    (!value.is_empty() && utf16_prefix(value, MAX_ID_LENGTH).len() == value.len()).then_some(value)
}

pub(super) fn text(value: &str, max: usize) -> Option<&str> {
    Some(utf16_prefix(value.trim(), max)).filter(|kept| !kept.is_empty())
}

// ! What the kit last saw of each synced account: it dates a state and a problem the app left
// undated from when it saw it start, leaving undated (`null`, unknown) what the account already
// had at its first read (after a restart, it may be days old), and tells which changes call for
// an early report: a state turning to an error or a
// warning, a pause starting or ending, a problem the account did not have. Progress, a channel
// change or points never do.
#[derive(Debug, Default)]
pub struct Changes {
    accounts: HashMap<(Platform, String), Seen>,
}

#[derive(Debug)]
struct Seen {
    state: AccountState,
    code: Option<StateCode>,
    since: Option<Timestamp>,
    problems: HashMap<ProblemKey, Option<Timestamp>>,
}

impl Changes {
    pub fn new() -> Self {
        Self::default()
    }

    // ! `true` when one of the synced accounts changed in a way the site should hear of now. An
    // account seen for the first time never does: it is the baseline.
    pub fn observe(&mut self, accounts: &mut [AccountStatus], now: Timestamp) -> bool {
        let mut wake = false;
        let mut listed = HashSet::with_capacity(accounts.len());

        for account in accounts.iter_mut().filter(|account| account.sync) {
            let key = (account.platform, account.platform_account_id.clone());
            let code = account.detail.as_ref().map(|detail| detail.code);
            let given = account.detail.as_ref().and_then(|detail| detail.since);
            let (seen, fresh) = match self.accounts.entry(key.clone()) {
                Entry::Occupied(entry) => {
                    let seen = entry.into_mut();

                    if seen.state != account.state {
                        wake |=
                            matches!(account.state, AccountState::Error | AccountState::Warning)
                                || (seen.state == AccountState::Paused)
                                    != (account.state == AccountState::Paused);
                    }

                    if (seen.state, seen.code) != (account.state, code) {
                        seen.state = account.state;
                        seen.code = code;
                        seen.since = Some(given.unwrap_or(now));
                    }

                    (seen, false)
                }
                Entry::Vacant(entry) => (
                    entry.insert(Seen {
                        state: account.state,
                        code,
                        since: given,
                        problems: HashMap::new(),
                    }),
                    true,
                ),
            };

            if let Some(detail) = account.detail.as_mut() {
                detail.since = detail.since.or(seen.since);
            }

            if let Some(sheet) = account.sheet.as_mut() {
                let mut problems = HashMap::with_capacity(sheet.problems.len());

                for problem in &mut sheet.problems {
                    let key = problem.key();
                    let since = match seen.problems.get(&key) {
                        Some(since) => *since,
                        None if fresh => problem.since,
                        None => {
                            wake = true;
                            Some(problem.since.unwrap_or(now))
                        }
                    };

                    problem.since = problem.since.or(since);
                    problems.insert(key, since);
                }

                seen.problems = problems;
            }

            listed.insert(key);
        }

        self.accounts.retain(|key, _| listed.contains(key));

        wake
    }
}

// ! A failed report is retried after `MIN_SEND_GAP`, doubling at each
// failure up to `MAX_BACKOFF`, so one lost report never leaves the
// installation silent long enough to read offline; a refusal that waiting
// cannot fix (a 4xx other than 429: a route missing, a body refused) waits
// `MAX_BACKOFF` at once.
#[derive(Debug, Clone, Default)]
pub struct Backoff {
    failures: u32,
}

impl Backoff {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn failures(&self) -> u32 {
        self.failures
    }

    pub fn after(&mut self, outcome: &Result<(), Error>) -> Duration {
        match outcome {
            Ok(()) | Err(Error::SignedOut | Error::Revoked) => {
                self.failures = 0;
                SYNC_INTERVAL
            }
            Err(Error::RateLimited { retry_after }) => {
                let wait = self.grow();

                retry_after_within(*retry_after, MIN_SEND_GAP, MAX_BACKOFF, wait)
            }
            Err(Error::Status { status }) if (400..500).contains(status) => {
                self.failures = self.failures.saturating_add(1);
                MAX_BACKOFF
            }
            Err(_) => self.grow(),
        }
    }

    fn grow(&mut self) -> Duration {
        self.failures = self.failures.saturating_add(1);

        let factor = 1u32
            .checked_shl((self.failures - 1).min(16))
            .unwrap_or(u32::MAX);

        MIN_SEND_GAP.saturating_mul(factor).min(MAX_BACKOFF)
    }
}

#[derive(Clone)]
pub struct Heartbeat {
    session: Session,
    source: Arc<dyn StatusSource>,
    events: SiteEvents,
    name: MinerName,
    version: String,
    started_at: Timestamp,
    // ! `Arc`: `Heartbeat` stays `Clone` (`watch::Sender` is not).
    elsewhere: Arc<watch::Sender<Vec<ElsewhereNotice>>>,
    changes: Arc<Mutex<Changes>>,
}

impl Heartbeat {
    pub fn new(
        session: Session,
        source: Arc<dyn StatusSource>,
        events: SiteEvents,
        name: MinerName,
        version: impl Into<String>,
        started_at: Timestamp,
    ) -> Self {
        Self {
            session,
            source,
            events,
            name,
            version: version.into(),
            started_at,
            elsewhere: Arc::new(watch::Sender::new(Vec::new())),
            changes: Arc::new(Mutex::new(Changes::new())),
        }
    }

    // ! The site's answer to the latest report, read synchronously: a snapshot taken right after
    // a report reads it at once, with no loop of its own to keep running.
    pub fn elsewhere(&self) -> Vec<ElsewhereNotice> {
        self.elsewhere.borrow().clone()
    }

    pub fn elsewhere_changes(&self) -> watch::Receiver<Vec<ElsewhereNotice>> {
        self.elsewhere.subscribe()
    }

    fn set_elsewhere(&self, notices: Vec<ElsewhereNotice>) {
        self.elsewhere.send_if_modified(|current| {
            let changed = *current != notices;

            *current = notices;
            changed
        });
    }

    // ! Signed out or revoked, nothing is read or sent, and the queued events
    // are dropped. Events a later try may deliver (the accounts unreadable,
    // the site out of reach, failing or rate limiting) go back to the queue;
    // any other refusal drops them, never sent again. An answered online
    // report is followed by its sheets.
    // ! The `elsewhere` notices only ever hold the site's answer to the latest report: a report
    // not sent, not answered or not readable, and an offline one, clear them, so a notice never
    // outlives the site's check.
    pub async fn send(&self, online: bool) -> Result<usize, Error> {
        self.cycle(online, &CancellationToken::new()).await
    }

    async fn cycle(&self, online: bool, cancel: &CancellationToken) -> Result<usize, Error> {
        let report = match self.report(online).await {
            Ok(report) => report,
            Err(error) => {
                self.set_elsewhere(Vec::new());

                return Err(error);
            }
        };

        self.send_sheets(&report.sheets, cancel).await;

        Ok(report.accounts)
    }

    async fn report(&self, online: bool) -> Result<StatusReport, Error> {
        match self.session.state() {
            ConnectionState::SignedOut
            | ConnectionState::Unreachable {
                signed_in: false, ..
            } => {
                self.events.clear();

                return Err(Error::SignedOut);
            }
            ConnectionState::Revoked => {
                self.events.clear();

                return Err(Error::Revoked);
            }
            ConnectionState::Connected
            | ConnectionState::Unreachable {
                signed_in: true, ..
            } => {}
        }

        let detail = if online {
            Detail::Sheets
        } else {
            Detail::Status
        };
        let mut accounts = self
            .source
            .accounts(detail)
            .await
            .map_err(Error::Accounts)?;
        let now = Timestamp::now();

        locked(&self.changes).observe(&mut accounts, now);

        let events = self.events.take(now);
        let name = self.name.pending();
        let report = encode_report(
            &accounts,
            &events,
            ReportInstallation {
                online,
                version: &self.version,
                started_at: self.started_at,
                name: name.as_ref(),
            },
            now,
            Offset::UTC,
        );
        let sent = self
            .session
            .send(Method::PUT, STATUS_PATH, Some(report.body.clone()))
            .await;

        if let Err(error) = &sent {
            if retried(error) {
                self.events.put_back(events);
            }
        }

        // ! A response the site answers but this app cannot parse never fails the report itself
        // (it went through, HTTP-wise): only what it would have told stays unread this cycle.
        let answer = read_json::<StatusResponse>(sent?).await.ok();
        let (notices, name_answer) = match answer {
            Some(answer) => (
                elsewhere_notices(answer.miner_status.accounts),
                Some(answer.miner_status.name),
            ),
            None => (Vec::new(), None),
        };

        self.name.adopt(name.as_ref(), name_answer);
        self.set_elsewhere(if online { notices } else { Vec::new() });

        Ok(report)
    }

    // ! One batch after the other, in the report's order. The first that fails ends the cycle:
    // its sheets and the rest wait for the next report, never queued. A rate limit short enough
    // is waited for once.
    async fn send_sheets(&self, sheets: &[EncodedSheet], cancel: &CancellationToken) {
        let mut rest = sheets;
        let mut waited = false;

        while !rest.is_empty() {
            let (body, count) = encode_batch(rest, Timestamp::now(), Offset::UTC);
            let sent = self
                .session
                .send_keeping(
                    Method::PUT,
                    DETAIL_PATH,
                    Some(body),
                    Some(StatusCode::BAD_REQUEST),
                )
                .await;

            match sent {
                Ok(response) if response.status() == StatusCode::BAD_REQUEST => {
                    let code = read_json::<Refusal>(response)
                        .await
                        .map(|refusal| refusal.code)
                        .unwrap_or_default();

                    tracing::warn!(status = 400, %code, "account sheets refused by the product API");

                    return;
                }
                Ok(_) => rest = &rest[count..],
                Err(Error::RateLimited {
                    retry_after: Some(after),
                }) if !waited && after <= MAX_SHEETS_RETRY_AFTER => {
                    waited = true;

                    tokio::select! {
                        () = cancel.cancelled() => return,
                        () = tokio::time::sleep(after) => {}
                    }
                }
                Err(Error::Status { status }) => {
                    tracing::warn!(status, "account sheets refused by the product API");

                    return;
                }
                Err(error) => {
                    tracing::debug!(%error, "account sheets not sent, they wait for the next report");

                    return;
                }
            }
        }
    }

    // ! Read after the app's changes gathered for `CHANGE_CHECK_DELAY`: `true` when they call for
    // an early report.
    async fn changed_enough(&self) -> bool {
        match self.source.accounts(Detail::Sheets).await {
            Ok(mut accounts) => locked(&self.changes).observe(&mut accounts, Timestamp::now()),
            Err(_) => false,
        }
    }

    // ! A fresh sign-in (from signed out or revoked to connected) is told at
    // once rather than at the next tick, a queued event, a wake or a change
    // worth it (`Changes`) as soon as the API's one report a minute allows.
    // `changed` is the app's own signal that something it shows changed. Ends
    // with an `online: false` report when `cancel` fires, only while the
    // product API answers: an app stopping never waits on a dead site.
    pub async fn run(&self, changed: Arc<Notify>, cancel: CancellationToken) {
        let mut backoff = Backoff::new();
        let mut states = self.session.subscribe();
        let mut signed_out = !states.borrow_and_update().signed_in();
        let mut due = tokio::time::Instant::now() + FIRST_SEND_DELAY;
        let mut last_sent: Option<tokio::time::Instant> = None;
        let mut check_at: Option<tokio::time::Instant> = None;
        let mut app_changed = pin!(changed.notified());

        app_changed.as_mut().enable();

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                () = tokio::time::sleep_until(due) => {}
                () = self.events.queued() => {
                    due = event_due(due, last_sent, backoff.failures(), tokio::time::Instant::now());

                    continue;
                }
                () = app_changed.as_mut() => {
                    app_changed.set(changed.notified());
                    app_changed.as_mut().enable();

                    let now = tokio::time::Instant::now();

                    if !signed_out && check_at.is_none() && event_due(due, last_sent, backoff.failures(), now) < due {
                        check_at = Some(now + CHANGE_CHECK_DELAY);
                    }

                    continue;
                }
                () = sleep_until_some(check_at) => {
                    check_at = None;

                    if self.changed_enough().await {
                        due = event_due(due, last_sent, backoff.failures(), tokio::time::Instant::now());
                    }

                    continue;
                }
                changed = states.changed() => {
                    if changed.is_err() {
                        break;
                    }

                    let state = states.borrow_and_update().clone();
                    let signed_in = signed_out && state == ConnectionState::Connected;

                    signed_out = !state.signed_in();

                    if signed_out {
                        self.events.clear();
                    }

                    if !signed_in {
                        continue;
                    }
                }
            }

            let named = self.name.view();
            let outcome = self.cycle(true, &cancel).await.map(drop);

            // ! A name given on the site came with the answer: the app shows it at once.
            if self.name.view() != named {
                changed.notify_waiters();
            }

            let now = tokio::time::Instant::now();

            log(&outcome);
            last_sent = Some(now);
            due = now + backoff.after(&outcome);

            if outcome.is_ok() && !self.events.is_empty() {
                due = due.min(now + MIN_SEND_GAP);
            }
        }

        if self.session.state() == ConnectionState::Connected {
            log(&self.send(false).await.map(drop));
        }
    }
}

#[derive(Deserialize)]
struct Refusal {
    #[serde(default)]
    code: String,
}

// ! The next report once an event is queued: a minute after the last one (the API's
// limit) when that is sooner than planned. Before the first report, or while a
// failure's backoff or a `Retry-After` holds, the plan stays.
pub fn event_due(
    due: tokio::time::Instant,
    last_sent: Option<tokio::time::Instant>,
    failures: u32,
    now: tokio::time::Instant,
) -> tokio::time::Instant {
    match (failures, last_sent) {
        (0, Some(last)) => due.min((last + MIN_SEND_GAP).max(now)),
        _ => due,
    }
}

fn retried(error: &Error) -> bool {
    match error {
        Error::RateLimited { .. } => true,
        Error::Status { status } => *status >= 500,
        error => error.is_unreachable(),
    }
}

fn log(outcome: &Result<(), Error>) {
    match outcome {
        Ok(()) | Err(Error::SignedOut | Error::Revoked) => {}
        Err(error) if error.is_unreachable() => {
            tracing::debug!(%error, "live status waits for the product API");
        }
        Err(error) => tracing::debug!(%error, "live status not sent"),
    }
}
