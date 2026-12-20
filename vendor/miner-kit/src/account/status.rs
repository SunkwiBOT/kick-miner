// ! The live status of an installation and its accounts (`PUT /me/miner-status`,
// version 2 of its JSON shape): sent every `SYNC_INTERVAL` while the app
// is linked to the product API, from its own task, so farming never waits for
// it. An account with sync off is listed by id and login only. It carries the
// site events queued since the last report (`site_events`), and leaves sooner
// when one is waiting or the app asks for one (`SiteEvents::wake`).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use jiff::Timestamp;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use super::api::read_json;
use super::error::retry_after_within;
use super::site_events::{SiteEvent, SiteEvents};
use super::stats::{utf16_prefix, Platform, MAX_ID_LENGTH, MAX_LOGIN_LENGTH, MAX_NAME_LENGTH};
use super::{ConnectionState, Error, Session, SYNC_INTERVAL};

pub const STATUS_VERSION: u8 = 2;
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

const ACCOUNTS_PREFIX: &[u8] = b",\"accounts\":[";
const REPORT_SUFFIX: &[u8] = b"]}";

pub type SourceError = Box<dyn std::error::Error + Send + Sync>;

pub type StatusFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<AccountStatus>, SourceError>> + Send + 'a>>;

// ! Every account of the installation, in the order the app shows them.
// `drops` and `points` are read only for an account with `sync` on. An
// error is never an empty installation: nothing is sent on it.
pub trait StatusSource: Send + Sync {
    fn accounts(&self) -> StatusFuture<'_>;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatus {
    pub platform: Platform,
    pub platform_account_id: String,
    pub platform_login: String,
    pub sync: bool,
    pub state: AccountState,
    pub drops: Option<DropsStatus>,
    pub points: Option<PointsStatus>,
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
}

// ! Only `minerStatus.accounts[].elsewhere` is read: every other field of the site's answer is
// ignored by serde, never declared here.
#[derive(Deserialize)]
struct StatusResponse {
    #[serde(rename = "minerStatus")]
    miner_status: StatusResponseMinerStatus,
}

fn elsewhere_notices(response: StatusResponse) -> Vec<ElsewhereNotice> {
    response
        .miner_status
        .accounts
        .into_iter()
        .filter_map(|account| {
            account.elsewhere.map(|elsewhere| ElsewhereNotice {
                platform_account_id: account.platform_account_id,
                last_seen_at: elsewhere.last_seen_at,
            })
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportHead<'a> {
    version: u8,
    sent_at: Timestamp,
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

#[derive(Debug, Clone)]
pub struct StatusReport {
    pub body: Bytes,
    pub accounts: usize,
}

// ! `now` and `started_at` give the uptime; `online` is false only for the
// last report an app sends as it stops. An event leaves only about an
// account listed with sync on: one with sync off, or no longer in the
// installation, is left out.
pub fn encode_report(
    accounts: &[AccountStatus],
    events: &[SiteEvent],
    online: bool,
    version: &str,
    started_at: Timestamp,
    now: Timestamp,
) -> StatusReport {
    let head = ReportHead {
        version: STATUS_VERSION,
        sent_at: now,
        installation: InstallationStatus {
            online,
            version: utf16_prefix(version.trim(), MAX_VERSION_LENGTH),
            started_at,
            uptime_seconds: u64::try_from(now.duration_since(started_at).as_secs()).unwrap_or(0),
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

    for account in accounts {
        if kept == MAX_STATUS_ACCOUNTS {
            break;
        }

        let Some(report) = account_report(account) else {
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
    }

    out.extend_from_slice(REPORT_SUFFIX);

    StatusReport {
        body: out.into(),
        accounts: kept,
    }
}

fn account_report(account: &AccountStatus) -> Option<AccountReport<'_>> {
    let (state, drops, points) = if account.sync {
        (
            Some(account.state),
            account.drops.as_ref().and_then(drops_report),
            account.points.as_ref().and_then(points_report),
        )
    } else {
        (None, None, None)
    };

    Some(AccountReport {
        platform: account.platform,
        platform_account_id: id(&account.platform_account_id)?,
        platform_login: text(&account.platform_login, MAX_LOGIN_LENGTH)?,
        sync: account.sync,
        state,
        drops,
        points,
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
fn id(value: &str) -> Option<&str> {
    (!value.is_empty() && utf16_prefix(value, MAX_ID_LENGTH).len() == value.len()).then_some(value)
}

fn text(value: &str, max: usize) -> Option<&str> {
    Some(utf16_prefix(value.trim(), max)).filter(|kept| !kept.is_empty())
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
    version: String,
    started_at: Timestamp,
    // ! `Arc`: `Heartbeat` stays `Clone` (`watch::Sender` is not).
    elsewhere: Arc<watch::Sender<Vec<ElsewhereNotice>>>,
}

impl Heartbeat {
    pub fn new(
        session: Session,
        source: Arc<dyn StatusSource>,
        events: SiteEvents,
        version: impl Into<String>,
        started_at: Timestamp,
    ) -> Self {
        Self {
            session,
            source,
            events,
            version: version.into(),
            started_at,
            elsewhere: Arc::new(watch::Sender::new(Vec::new())),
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
    // any other refusal drops them, never sent again.
    // ! The `elsewhere` notices only ever hold the site's answer to the latest report: a report
    // not sent, not answered or not readable, and an offline one, clear them, so a notice never
    // outlives the site's check.
    pub async fn send(&self, online: bool) -> Result<usize, Error> {
        let (sent, notices) = match self.report(online).await {
            Ok((accounts, notices)) => (Ok(accounts), notices),
            Err(error) => (Err(error), Vec::new()),
        };

        self.set_elsewhere(notices);
        sent
    }

    async fn report(&self, online: bool) -> Result<(usize, Vec<ElsewhereNotice>), Error> {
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

        let accounts = self.source.accounts().await.map_err(Error::Accounts)?;
        let now = Timestamp::now();
        let events = self.events.take(now);
        let report = encode_report(
            &accounts,
            &events,
            online,
            &self.version,
            self.started_at,
            now,
        );
        let sent = self
            .session
            .send(Method::PUT, STATUS_PATH, Some(report.body))
            .await;

        if let Err(error) = &sent {
            if retried(error) {
                self.events.put_back(events);
            }
        }

        // ! A response the site answers but this app cannot parse never fails the report itself
        // (it went through, HTTP-wise): only the cross-installation notices stay empty this cycle.
        let response = sent?;
        let notices = if online {
            read_json::<StatusResponse>(response)
                .await
                .map(elsewhere_notices)
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        Ok((report.accounts, notices))
    }

    // ! A fresh sign-in (from signed out or revoked to connected) is told at
    // once rather than at the next tick, a queued event or a wake as soon as
    // the API's one report a minute allows. Ends with an `online: false` report when
    // `cancel` fires, only while the product API answers: an app stopping
    // never waits on a dead site.
    pub async fn run(&self, cancel: CancellationToken) {
        let mut backoff = Backoff::new();
        let mut states = self.session.subscribe();
        let mut signed_out = !states.borrow_and_update().signed_in();
        let mut due = tokio::time::Instant::now() + FIRST_SEND_DELAY;
        let mut last_sent: Option<tokio::time::Instant> = None;

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                () = tokio::time::sleep_until(due) => {}
                () = self.events.queued() => {
                    due = event_due(due, last_sent, backoff.failures(), tokio::time::Instant::now());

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

            let outcome = self.send(true).await.map(drop);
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
