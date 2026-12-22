// ! The app's side of the user's kick-alerts.com account (`miner_kit::account::link`):
// where it is (`MINER_API_URL`), what the live status says of an account, and
// how a refusal reads in the app's own errors.

use std::sync::{Arc, OnceLock};

use jiff::Timestamp;
use miner_kit::account::link::{Link, LinkApp};
use miner_kit::account::sheet::AccountSheet;
use miner_kit::account::site;
use miner_kit::account::stats::SqliteStatsQueue;
use miner_kit::account::status::{
    AccountStatus as LiveAccount, DropsStatus, PointsStatus, StateCode, StateDetail,
};
use miner_kit::account::{Config, Error as KitError};
use miner_kit::vault::SharedVault;
use tokio::sync::Notify;
use url::Url;

pub use miner_kit::account::stats::{ClaimEntry, Platform, StatsEntry, StatsKind};

use crate::api::{AccountStatus, InstallKind, SlotView};
use crate::config::AccountSettings;
use crate::error::{Error, ErrorCode, Result};
use crate::scheduler::SlotPurpose;
use crate::store::Store;

pub type SiteAccount = Link<Store, ErrorCode>;

// ! The API seeds the official applications with these readable ids.
pub const CLIENT_ID: &str = "kick-miner";

pub const PLATFORM: Platform = Platform::Kick;

pub const API_URL: &str = "https://api.kick-alerts.com";
pub const SITE_URL: &str = "https://kick-alerts.com";

// ! Points the app at another API (staging, a local test server).
pub const API_URL_VARIABLE: &str = "MINER_API_URL";

pub use site::SITE_URL_VARIABLE;

pub fn default_api_url() -> Url {
    Url::parse(API_URL).expect("the API address is valid")
}

fn real_site_url() -> Url {
    Url::parse(SITE_URL).expect("the site address is valid")
}

// ! Set once at start (`use_site`), from the API the app talks to: read by
// every link the app builds or opens, and sent to the dashboard in the snapshot.
static SITE: OnceLock<Url> = OnceLock::new();

// ! The product site (`site::effective_site`): the real one, or the test
// site of a test server on this machine.
pub fn parse_site_url(api_url: &Url, test_site: Option<&str>) -> Result<Url> {
    site::effective_site(&real_site_url(), api_url, test_site)
        .map_err(|error| Error::InvalidRequest(error.to_string()))
}

pub fn use_site(url: Url) {
    let _ = SITE.set(url);
}

pub fn site_url() -> Url {
    SITE.get().cloned().unwrap_or_else(real_site_url)
}

// ! The site's address as links are written from it: no trailing slash.
pub fn site_address() -> String {
    site_url().as_str().trim_end_matches('/').to_owned()
}

// ! A link the app may open or show as the product site's own.
pub fn is_site_url(url: &Url) -> bool {
    site::same_site(&site_url(), url)
}

pub fn parse_api_url(value: &str) -> Result<Url> {
    let url = Url::parse(value)
        .map_err(|_| Error::InvalidRequest(format!("{API_URL_VARIABLE} is not an address")))?;

    // ! The sign-in and its refresh token travel to it: plain HTTP only for
    // a test server on this machine.
    let secure = url.scheme() == "https" || (url.scheme() == "http" && site::is_loopback(&url));

    if url.host().is_none() || !secure {
        return Err(Error::InvalidRequest(format!(
            "{API_URL_VARIABLE} must be an https address (http only on this machine)"
        )));
    }

    Ok(url)
}

pub fn config(api_url: Url, install_kind: InstallKind, install_id: &str) -> Config {
    Config::new(
        api_url,
        site_url(),
        CLIENT_ID,
        crate::user_agent(install_kind),
        install_id,
    )
}

pub fn link(
    config: Config,
    install_kind: InstallKind,
    store: &Store,
    vault: SharedVault,
    changed: Arc<Notify>,
) -> Result<Arc<SiteAccount>> {
    let queue = SqliteStatsQueue::new(store.connect()?)
        .map_err(|error| Error::Storage(error.to_string()))?;
    let app = LinkApp {
        app: crate::app(install_kind),
        install_kind,
        problem: |error| failure(error).code(),
    };

    Ok(Link::new(
        config,
        app,
        Arc::new(store.clone()),
        vault,
        queue,
        changed,
    ))
}

// ! What the live status reads of one account: its record, the status the app shows, its task's
// slots and sheet (none without a task).
pub struct LiveRead<'a> {
    pub id: &'a str,
    pub login: &'a str,
    pub settings: &'a AccountSettings,
    pub status: AccountStatus,
    pub problem: Option<ErrorCode>,
    // ! The end of the quiet hours under way, `None` outside them.
    pub quiet_until: Option<Timestamp>,
    pub now: Timestamp,
    pub slots: &'a [SlotView],
    // ! A claim of this account Kick refused (`KickRejected`) is a problem of its sheet, not
    // Kick out of reach.
    pub claim_refused: bool,
    pub sheet: Option<AccountSheet>,
}

// ! One account of the live status: its first Drops slot and its first
// points slot, why it is in its state, and its sheet, only when it syncs
// (miner-kit leaves them out otherwise).
pub fn live_account(read: LiveRead<'_>) -> LiveAccount {
    let LiveRead {
        id,
        login,
        settings,
        status,
        problem,
        quiet_until,
        now,
        slots,
        claim_refused,
        sheet,
    } = read;
    let sync = settings.sync_account;
    let state = status.state(problem);
    let channel_id = |slot: &SlotView| slot.channel_id.to_string();
    let drops = slots
        .iter()
        .filter(|_| sync)
        .find_map(|slot| match (&slot.purpose, &slot.drop) {
            (SlotPurpose::Drop { .. }, Some(drop)) => Some(DropsStatus {
                channel_id: channel_id(slot),
                channel_login: slot.channel.login.clone(),
                campaign_id: drop.campaign_id.clone(),
                campaign_name: drop.campaign_name.clone(),
                drop_id: Some(drop.drop_id.clone()),
                drop_name: Some(drop.drop_name.clone()),
                progress_percent: progress_percent(drop.current_minutes, drop.required_minutes),
            }),
            _ => None,
        });
    let points = slots
        .iter()
        .filter(|_| sync)
        .find(|slot| matches!(slot.purpose, SlotPurpose::Points { .. }))
        .map(|slot| PointsStatus {
            channel_id: channel_id(slot),
            channel_login: slot.channel.login.clone(),
        });

    LiveAccount {
        platform: PLATFORM,
        platform_account_id: id.to_owned(),
        platform_login: login.to_owned(),
        sync,
        state,
        drops,
        points,
        detail: sync
            .then(|| match (status, problem) {
                (_, Some(code)) => Some(StateDetail::new(problem_state(code, claim_refused))),
                (AccountStatus::LoginRequired, None) => {
                    Some(StateDetail::new(StateCode::SessionExpired))
                }
                (AccountStatus::Paused, None) => StateDetail::pause(
                    !settings.enabled,
                    settings.paused_until.filter(|until| *until > now),
                    quiet_until,
                ),
                _ => None,
            })
            .flatten(),
        sheet: sheet.filter(|_| sync),
    }
}

// ! The problem that decides the state, as the site words it.
fn problem_state(code: ErrorCode, claim_refused: bool) -> StateCode {
    match code {
        ErrorCode::SessionExpired | ErrorCode::InvalidToken => StateCode::SessionExpired,
        ErrorCode::InvalidProxy | ErrorCode::ProxyUnreadable => StateCode::ProxyUnusable,
        ErrorCode::WatchSocketBlocked | ErrorCode::RequestBlocked => StateCode::WatchBlocked,
        ErrorCode::KickRejected if claim_refused => StateCode::Other,
        ErrorCode::KickUnavailable | ErrorCode::KickRejected => StateCode::PlatformUnavailable,
        ErrorCode::NetworkError | ErrorCode::WatchSocketUnreachable => StateCode::NetworkError,
        _ => StateCode::Other,
    }
}

fn progress_percent(current: u32, required: u32) -> Option<u8> {
    if required == 0 {
        return None;
    }

    let percent = u64::from(current.min(required)) * 100 / u64::from(required);

    u8::try_from(percent).ok()
}

pub(crate) fn failure(error: KitError) -> Error {
    match error {
        KitError::Transport(_) | KitError::Unavailable { .. } => Error::AccountUnreachable,
        KitError::ProxyUnusable => Error::ProxyUnreadable,
        KitError::SignedOut | KitError::Revoked => Error::AccountSignedOut,
        KitError::RateLimited { .. } => Error::ActionRateLimited,
        KitError::Locked => Error::VaultLocked,
        KitError::AlreadySignedIn => Error::InvalidRequest(KitError::AlreadySignedIn.to_string()),
        KitError::TokenStore(error) | KitError::StatsQueue(error) | KitError::Accounts(error) => {
            Error::Storage(error.to_string())
        }
        other => Error::AccountRefused(other.to_string()),
    }
}
