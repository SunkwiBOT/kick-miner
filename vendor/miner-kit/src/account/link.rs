// ! The user's account on the product site: the device sign-in, its tokens sealed
// in the vault, the connection state the banners follow, and what the synced
// accounts send to it (hourly stats, live status). Mining never waits for
// it: a site out of reach only leaves the banner, the stats and the status
// waiting.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::{watch, Notify};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use super::miner_name::{MinerName, MinerNameView, NameError};
use super::site_events::{SiteEvent, SiteEvents};
use super::stats::{ClaimEntry, SqliteStatsQueue, Stats, StatsEntry, StatsOwner};
use super::status::{ElsewhereNotice, Heartbeat, StatusSource};
use super::{
    Config, ConnectionState, DeviceAuthorization, Error, InstallationInfo, Route, Session,
    StoreError, TokenPair, TokenStore, SYNC_INTERVAL,
};
use crate::install::InstallKind;
use crate::store::Settings;
use crate::sync::{locked, read_locked, write_locked};
use crate::vault::{Row, Sealed, SharedVault, VaultError};
use crate::App;

// ! The sign-in the queued stats belong to (`StatsOwner`): made anew at
// each sign-in, removed at its end.
pub const STATS_OWNER_KEY: &str = "account_stats_owner";
// ! The last stats and live status leave within this, or not at all: a lock
// must not wait on a site that hangs while the key is still in memory, and a
// container stop (10 s grace) must not kill the app before it saved its state.
pub const FINAL_SEND_TIMEOUT: Duration = Duration::from_secs(3);

// ! The one row the token pair is sealed in, whatever table the app keeps it in.
pub const TOKENS_ROW: Row<'static> = Row {
    table: "account_token",
    column: "tokens",
    key: "1",
};

// ! The app's store: its settings and the one sealed row of the token pair.
pub trait LinkStore: Settings {
    fn sealed_tokens(&self) -> Result<Option<Sealed>, StoreError>;

    fn save_sealed_tokens(&self, sealed: &Sealed) -> Result<(), StoreError>;

    fn clear_tokens(&self) -> Result<(), StoreError>;
}

// ! What the banners follow: `UNAVAILABLE` while the vault is locked (the
// sign-in is sealed in it), then the session's own state: `REVOKED` is the
// orange « Disconnected » banner, `UNREACHABLE` the grey one, dated by the
// last catalogue read from the product API.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "AccountConnectionType")
)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountConnection {
    #[default]
    Unavailable,
    SignedOut,
    Connected,
    Unreachable {
        since: Timestamp,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        last_catalogue_at: Option<Timestamp>,
        signed_in: bool,
    },
    Revoked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountConnectionKind {
    Unavailable,
    SignedOut,
    Connected,
    Unreachable,
    Revoked,
}

impl AccountConnection {
    pub const fn kind(&self) -> AccountConnectionKind {
        match self {
            Self::Unavailable => AccountConnectionKind::Unavailable,
            Self::SignedOut => AccountConnectionKind::SignedOut,
            Self::Connected => AccountConnectionKind::Connected,
            Self::Unreachable { .. } => AccountConnectionKind::Unreachable,
            Self::Revoked => AccountConnectionKind::Revoked,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountSignInStatus {
    Waiting,
    Denied,
    Expired,
    Failed,
}

// ! The device sign-in in progress: kept after a denial, an expiry or a
// failure until the next start or a cancel, gone once it succeeds. `P` is the
// app's own error code for a failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "AccountSignInType"))]
#[serde(bound(deserialize = "P: Deserialize<'de>"))]
pub struct AccountSignIn<P> {
    pub status: AccountSignInStatus,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub verification_uri_complete: Option<String>,
    pub expires_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<P>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "AccountProfileType"))]
pub struct AccountProfile {
    pub display_name: String,
    // ! A `data:` address, fetched by the app (`avatar`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "AccountViewType"))]
#[serde(bound(deserialize = "P: Deserialize<'de>"))]
pub struct AccountView<P> {
    pub connection: AccountConnection,
    // ! `SYNC_INTERVAL`, for the texts that tell how often the site hears from the app.
    pub sync_minutes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub sign_in: Option<AccountSignIn<P>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub profile: Option<AccountProfile>,
    // ! This installation's name on the site, and the default the API gave it.
    #[serde(default)]
    pub miner_name: MinerNameView,
}

// ! The profile shown, with its picture's address on the site: a picture that did not change there
// is not fetched again at each read.
struct KnownProfile {
    shown: AccountProfile,
    avatar_source: Option<String>,
}

impl<P> Default for AccountView<P> {
    fn default() -> Self {
        Self {
            connection: AccountConnection::default(),
            sync_minutes: SYNC_INTERVAL.as_secs() / 60,
            sign_in: None,
            profile: None,
            miner_name: MinerNameView::default(),
        }
    }
}

impl From<ConnectionState> for AccountConnection {
    fn from(state: ConnectionState) -> Self {
        match state {
            ConnectionState::SignedOut => Self::SignedOut,
            ConnectionState::Connected => Self::Connected,
            ConnectionState::Unreachable {
                since,
                last_catalogue_at,
                signed_in,
            } => Self::Unreachable {
                since,
                last_catalogue_at,
                signed_in,
            },
            ConnectionState::Revoked => Self::Revoked,
        }
    }
}

// ! The app is locked: its key is not in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the app is locked")]
pub struct Locked;

// ! The token pair is sealed whole in one row, with the vault's current
// key read under its lock (see `SharedVault`).
struct VaultTokenStore<S> {
    store: Arc<S>,
    vault: SharedVault,
}

impl<S: LinkStore> TokenStore for VaultTokenStore<S> {
    fn load(&self) -> Result<Option<TokenPair>, StoreError> {
        let vault = read_locked(&self.vault);
        let vault = vault.as_ref().ok_or(Locked)?;
        let Some(sealed) = self.store.sealed_tokens()? else {
            return Ok(None);
        };
        let plain = vault.open(TOKENS_ROW, &sealed)?;

        Ok(Some(
            serde_json::from_slice(&plain).map_err(|_| VaultError::Invalid)?,
        ))
    }

    fn save(&self, tokens: &TokenPair) -> Result<(), StoreError> {
        let plain = Zeroizing::new(serde_json::to_vec(tokens).map_err(|_| VaultError::Invalid)?);
        let vault = read_locked(&self.vault);
        let vault = vault.as_ref().ok_or(Locked)?;

        self.store
            .save_sealed_tokens(&vault.seal(TOKENS_ROW, &plain)?)
    }

    fn clear(&self) -> Result<(), StoreError> {
        self.store.clear_tokens()
    }
}

// ! Lives while the vault is unlocked: the session holds the tokens read
// from it, the sender sends the stats and the heartbeat the live status
// every `SYNC_INTERVAL`, each once more when `cancel` ends it.
struct Active {
    session: Session,
    stats: Stats,
    cancel: CancellationToken,
    sender: JoinHandle<()>,
    heartbeat: JoinHandle<()>,
    // ! The `Heartbeat` itself, kept alongside its task: the site's own cross-installation
    // check (`ElsewhereNotice`) is read off it, synchronously, with no loop of its own.
    live_status: Heartbeat,
}

// ! `view` is `None` while the site is asked for a code: a cancel then
// already ends the flow, and its late answer opens nothing.
struct SignInFlow<P> {
    id: u64,
    view: Option<AccountSignIn<P>>,
    cancel: CancellationToken,
}

// ! What the app tells the product API about itself, and how it names a
// failed sign-in to its interface.
pub struct LinkApp<P> {
    pub app: App,
    pub install_kind: InstallKind,
    pub problem: fn(Error) -> P,
}

pub struct Link<S, P> {
    // ! Its `route` is never read: the current one lives in `route` below.
    config: Config,
    // ! The app's account proxy setting, for the session opened at
    // each unlock and the one running now.
    route: RwLock<Route>,
    app: LinkApp<P>,
    store: Arc<S>,
    vault: SharedVault,
    queue: Arc<SqliteStatsQueue>,
    // ! When the app started, for the live status's uptime.
    started_at: Timestamp,
    changed: Arc<Notify>,
    active: RwLock<Option<Active>>,
    sign_in: Mutex<Option<SignInFlow<P>>>,
    flows: AtomicU64,
    profile: Mutex<Option<KnownProfile>>,
    owner: StatsOwner,
    // ! Kept across locks: the heartbeat of each unlock empties it.
    site_events: SiteEvents,
    name: MinerName,
    // ! Whether the product API now knows this app as signed in: a list it reads
    // (`Feed::wake`) is read again at each change, under the caller's new allowance.
    signed_in: watch::Sender<bool>,
}

impl<S: LinkStore, P: Clone + Send + 'static> Link<S, P> {
    pub fn new(
        mut config: Config,
        app: LinkApp<P>,
        store: Arc<S>,
        vault: SharedVault,
        queue: SqliteStatsQueue,
        changed: Arc<Notify>,
    ) -> Arc<Self> {
        let route = std::mem::take(&mut config.route);
        let name = MinerName::new(store.clone());

        Arc::new(Self {
            config,
            route: RwLock::new(route),
            app,
            store,
            vault,
            queue: Arc::new(queue),
            started_at: Timestamp::now(),
            changed,
            active: RwLock::new(None),
            sign_in: Mutex::new(None),
            flows: AtomicU64::new(0),
            profile: Mutex::new(None),
            owner: StatsOwner::default(),
            site_events: SiteEvents::new(),
            name,
            signed_in: watch::Sender::new(false),
        })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn signed_in_changes(&self) -> watch::Receiver<bool> {
        self.signed_in.subscribe()
    }

    // ! Empty while the account is not active (locked, or no sign-in yet): nothing it could
    // tell about another installation anyway.
    pub fn elsewhere(&self) -> Vec<ElsewhereNotice> {
        read_locked(&self.active)
            .as_ref()
            .map(|active| active.live_status.elsewhere())
            .unwrap_or_default()
    }

    fn tell_signed_in(&self, signed_in: bool) {
        self.signed_in.send_if_modified(|current| {
            let changed = *current != signed_in;

            *current = signed_in;
            changed
        });
    }

    pub fn route(&self) -> Route {
        read_locked(&self.route).clone()
    }

    // ! Every later request to the product API of the sign-in, the stats and
    // the live status goes through it. Stored first: a session opened at the
    // same moment either reads it or is the one `session()` then hands back.
    pub fn set_route(&self, route: Route) -> Result<(), Error> {
        *write_locked(&self.route) = route.clone();

        match self.session() {
            Some(session) => session.set_route(&route),
            None => Ok(()),
        }
    }

    pub fn session(&self) -> Option<Session> {
        read_locked(&self.active)
            .as_ref()
            .map(|active| active.session.clone())
    }

    pub fn stats(&self) -> Option<Stats> {
        read_locked(&self.active)
            .as_ref()
            .map(|active| active.stats.clone())
    }

    // ! Queued only while linked (connected, or the site out of reach for a
    // while): signed out, revoked or locked, the event is dropped.
    pub fn send_event(&self, event: SiteEvent) {
        let linked = self
            .session()
            .is_some_and(|session| session.state().signed_in());

        if linked {
            self.site_events.push(event);
        }
    }

    // ! The live status goes out as soon as the API's one report a minute allows, for a change the
    // site should show now (an account's sync switch). Signed out, the report sends nothing.
    pub fn wake_status(&self) {
        self.site_events.wake();
    }

    pub fn site_events(&self) -> SiteEvents {
        self.site_events.clone()
    }

    // ! Kept at once, sent with the next live status, which leaves early for it. `None` or a
    // blank name goes back to the default one.
    pub fn set_miner_name(&self, value: Option<&str>) -> Result<(), NameError> {
        if self.name.set(value, Timestamp::now())? {
            self.site_events.wake();
            self.changed.notify_waiters();
        }

        Ok(())
    }

    // ! Called once the vault is unlocked; `last_catalogue_at` dates the
    // catalogue kept from the last start, for the « unreachable » banner;
    // `accounts` lists the accounts for the live status.
    pub fn activate(
        self: &Arc<Self>,
        app: &CancellationToken,
        last_catalogue_at: Option<Timestamp>,
        accounts: Arc<dyn StatusSource>,
    ) {
        if read_locked(&self.vault).is_none() {
            return;
        }

        let mut active = write_locked(&self.active);

        if active.is_some() {
            return;
        }

        let session = match self.open_session() {
            Ok(session) => session,
            Err(error) => {
                tracing::error!(%error, "the account sign-in could not start");

                return;
            }
        };

        if let Some(at) = last_catalogue_at {
            session.set_last_catalogue_at(at);
        }

        self.owner.set(self.stats_owner(&session.state()));

        let stats = Stats::new(
            session.clone(),
            self.queue.clone(),
            self.owner.clone(),
            accounts.clone(),
        );
        let cancel = app.child_token();
        let sender = tokio::spawn({
            let stats = stats.clone();
            let cancel = cancel.clone();

            async move { stats.run(cancel).await }
        });
        let live_status = Heartbeat::new(
            session.clone(),
            accounts,
            self.site_events.clone(),
            self.name.clone(),
            self.app.app.version,
            self.started_at,
        );
        let heartbeat = tokio::spawn({
            let live_status = live_status.clone();
            let changed = self.changed.clone();
            let cancel = cancel.clone();

            async move { live_status.run(changed, cancel).await }
        });

        tokio::spawn(
            self.clone()
                .follow(session.clone(), stats.clone(), cancel.clone()),
        );

        *active = Some(Active {
            session,
            stats,
            cancel,
            sender,
            heartbeat,
            live_status,
        });
        drop(active);

        self.changed.notify_waiters();
    }

    fn open_session(&self) -> Result<Session, Error> {
        let tokens = Arc::new(VaultTokenStore {
            store: self.store.clone(),
            vault: self.vault.clone(),
        });
        let config = Config {
            route: self.route(),
            ..self.config.clone()
        };

        match Session::new(config.clone(), tokens.clone()) {
            // ! A sign-in no key opens any more (its key file made anew) can
            // never be used again: dropped, the user signs in again.
            Err(Error::TokenStore(error))
                if matches!(error.downcast_ref(), Some(VaultError::Invalid)) =>
            {
                tracing::error!("the account sign-in could not be read: sign in again");
                self.store.clear_tokens().map_err(Error::TokenStore)?;

                Session::new(config, tokens)
            }
            opened => opened,
        }
    }

    // ! The stored owner of a sign-in that goes on; one made for a sign-in
    // from before stats had owners. Signed out or revoked, none.
    fn stats_owner(&self, state: &ConnectionState) -> Option<String> {
        if !state.signed_in() {
            return None;
        }

        match self.store.setting(STATS_OWNER_KEY) {
            Ok(Some(owner)) => Some(owner),
            Ok(None) => Some(self.new_stats_owner()),
            Err(error) => {
                tracing::warn!(%error, "the account stats owner was not read: no stats recorded");

                None
            }
        }
    }

    fn new_stats_owner(&self) -> String {
        let owner = crate::ids::random_hex(16);

        if let Err(error) = self.store.set_setting(STATS_OWNER_KEY, &owner) {
            tracing::warn!(%error, "the account stats owner was not kept: stats queued now leave only before the app stops");
        }

        owner
    }

    // ! A sign-in that ended takes its queue with it. A sign-in completed
    // since keeps its own owner.
    async fn end_stats_owner(&self, stats: &Stats) {
        let Some(owner) = self.owner.current() else {
            return;
        };

        if !self.owner.clear_if(&owner) {
            return;
        }

        if let Err(error) = self.store.delete_setting(STATS_OWNER_KEY) {
            tracing::warn!(%error, "the account stats owner was not removed");
        }

        if let Err(error) = stats.forget().await {
            tracing::warn!(%error, "the stats of the ended sign-in were not removed");
        }
    }

    // ! Called before the vault locks and at shutdown: the last stats leave
    // while the key can still seal a refreshed token.
    pub async fn deactivate(&self) {
        self.cancel_sign_in();

        let active = write_locked(&self.active).take();

        *locked(&self.profile) = None;
        self.tell_signed_in(false);

        if let Some(active) = active {
            active.cancel.cancel();

            let stop_sender = active.sender.abort_handle();
            let stop_heartbeat = active.heartbeat.abort_handle();
            let finished = tokio::time::timeout(FINAL_SEND_TIMEOUT, async {
                tokio::join!(active.sender, active.heartbeat)
            })
            .await;

            match finished {
                Ok((sender, heartbeat)) => {
                    if let Err(error) = sender {
                        tracing::warn!(%error, "the account stats sender stopped abnormally");
                    }

                    if let Err(error) = heartbeat {
                        tracing::warn!(%error, "the account live status stopped abnormally");
                    }
                }
                Err(_) => {
                    tracing::warn!(
                        "the product API did not answer within {FINAL_SEND_TIMEOUT:?}: the last stats stay queued for the next start"
                    );
                    stop_sender.abort();
                    stop_heartbeat.abort();
                }
            }
        }

        self.changed.notify_waiters();
    }

    pub fn view(&self) -> AccountView<P> {
        let connection = read_locked(&self.active)
            .as_ref()
            .map_or(AccountConnection::Unavailable, |active| {
                active.session.state().into()
            });

        AccountView {
            connection,
            sync_minutes: SYNC_INTERVAL.as_secs() / 60,
            miner_name: self.name.view(),
            sign_in: locked(&self.sign_in)
                .as_ref()
                .and_then(|flow| flow.view.clone()),
            profile: locked(&self.profile)
                .as_ref()
                .map(|known| known.shown.clone()),
        }
    }

    pub async fn start_sign_in(self: &Arc<Self>) -> Result<AccountSignIn<P>, Error> {
        let (session, parent) = read_locked(&self.active)
            .as_ref()
            .map(|active| (active.session.clone(), active.cancel.clone()))
            .ok_or(Error::Locked)?;

        if session.state().signed_in() {
            return Err(Error::AlreadySignedIn);
        }

        let id = self.flows.fetch_add(1, Ordering::Relaxed);
        let cancel = parent.child_token();
        let replaced = locked(&self.sign_in).replace(SignInFlow {
            id,
            view: None,
            cancel: cancel.clone(),
        });

        if let Some(replaced) = replaced {
            replaced.cancel.cancel();
        }

        let installation = self.installation();
        let authorization = tokio::select! {
            () = cancel.cancelled() => return Err(Error::Cancelled),
            authorization = session.start_device_authorization(&installation) => authorization,
        };
        let authorization = match authorization {
            Ok(authorization) => authorization,
            Err(error) => {
                self.end_flow(id);

                return Err(error);
            }
        };
        let view = AccountSignIn {
            status: AccountSignInStatus::Waiting,
            user_code: authorization.user_code.clone(),
            verification_uri: authorization.verification_uri.clone(),
            verification_uri_complete: authorization.verification_uri_complete.clone(),
            expires_at: authorization.expires_at,
            problem: None,
        };

        {
            let mut flow = locked(&self.sign_in);
            let current = flow
                .as_mut()
                .filter(|flow| flow.id == id && !flow.cancel.is_cancelled())
                .ok_or(Error::Cancelled)?;

            current.view = Some(view.clone());
        }

        tokio::spawn(
            self.clone()
                .complete_sign_in(session, authorization, id, cancel),
        );
        self.changed.notify_waiters();

        Ok(view)
    }

    fn end_flow(&self, id: u64) {
        let mut flow = locked(&self.sign_in);

        if flow.as_ref().is_some_and(|flow| flow.id == id) {
            *flow = None;
        }
    }

    async fn complete_sign_in(
        self: Arc<Self>,
        session: Session,
        authorization: DeviceAuthorization,
        id: u64,
        cancel: CancellationToken,
    ) {
        let outcome = match session
            .complete_device_authorization(&authorization, &cancel)
            .await
        {
            Ok(()) => {
                tracing::info!("signed in to the account");
                self.owner.set(Some(self.new_stats_owner()));

                None
            }
            Err(Error::Cancelled) => return,
            Err(Error::AccessDenied) => Some((AccountSignInStatus::Denied, None)),
            Err(Error::DeviceCodeExpired) => Some((AccountSignInStatus::Expired, None)),
            Err(error) => {
                tracing::warn!(%error, "the account sign-in failed");

                Some((AccountSignInStatus::Failed, Some((self.app.problem)(error))))
            }
        };
        let mut flow = locked(&self.sign_in);

        if let Some(current) = flow.as_mut().filter(|flow| flow.id == id) {
            match outcome {
                Some((status, problem)) => {
                    if let Some(view) = current.view.as_mut() {
                        view.status = status;
                        view.problem = problem;
                    }
                }
                None => *flow = None,
            }
        }

        drop(flow);
        self.changed.notify_waiters();
    }

    pub fn cancel_sign_in(&self) {
        let flow = locked(&self.sign_in).take();

        if let Some(flow) = flow {
            flow.cancel.cancel();
            self.changed.notify_waiters();
        }
    }

    pub async fn sign_out(&self) -> Result<(), Error> {
        let session = self.session().ok_or(Error::Locked)?;

        self.cancel_sign_in();

        let outcome = session.sign_out().await;

        *locked(&self.profile) = None;
        self.changed.notify_waiters();

        match outcome {
            Ok(()) => Ok(()),
            Err(error @ Error::TokenStore(_)) => Err(error),
            Err(error) => {
                tracing::warn!(%error, "signed out, but the product API was not told: revoke the app there");

                Ok(())
            }
        }
    }

    pub fn record(&self, entry: &StatsEntry) {
        self.with_stats(|stats| stats.record(entry));
    }

    pub fn record_claim(&self, entry: &ClaimEntry) {
        self.with_stats(|stats| stats.record_claim(entry));
    }

    fn with_stats(&self, record: impl FnOnce(&Stats) -> Result<(), Error>) {
        let Some(stats) = self.stats() else {
            return;
        };

        match record(&stats) {
            Ok(()) => {}
            Err(error @ Error::InvalidStatsEntry { .. }) => {
                tracing::debug!(%error, "stats entry left out");
            }
            Err(error) => tracing::warn!(%error, "stats entry not kept"),
        }
    }

    fn installation(&self) -> InstallationInfo {
        InstallationInfo {
            version: self.app.app.version.to_owned(),
            kind: self.app.install_kind,
        }
    }

    // ! Each state change is a snapshot change. While `Connected`, the profile is read at once and
    // again every `SYNC_INTERVAL`: a name or a picture changed on the site shows without a new
    // sign-in.
    async fn follow(self: Arc<Self>, session: Session, stats: Stats, cancel: CancellationToken) {
        let mut states = session.subscribe();

        loop {
            let state = states.borrow_and_update().clone();
            let connected = matches!(state, ConnectionState::Connected);

            self.changed.notify_waiters();
            self.tell_signed_in(state.signed_in());

            if matches!(state, ConnectionState::SignedOut | ConnectionState::Revoked) {
                *locked(&self.profile) = None;
                self.end_stats_owner(&stats).await;
            }

            loop {
                if connected {
                    tokio::select! {
                        () = cancel.cancelled() => return,
                        () = self.read_profile(&session) => {}
                    }
                }

                tokio::select! {
                    () = cancel.cancelled() => return,
                    () = tokio::time::sleep(SYNC_INTERVAL), if connected => {}
                    changed = states.changed() => {
                        if changed.is_err() {
                            return;
                        }

                        break;
                    }
                }
            }
        }
    }

    async fn read_profile(&self, session: &Session) {
        let profile = match session.me().await {
            Ok(profile) => profile,
            Err(error) => {
                tracing::debug!(%error, "the account profile not read");

                return;
            }
        };
        let kept_avatar = locked(&self.profile)
            .as_ref()
            .filter(|known| known.avatar_source == profile.avatar_url)
            .and_then(|known| known.shown.avatar_url.clone());
        let avatar_url = match (kept_avatar, &profile.avatar_url) {
            (Some(kept), _) => Some(kept),
            (None, Some(address)) => {
                super::avatar::fetch(
                    address,
                    &self.config.site_url,
                    &self.config.user_agent,
                    &self.route(),
                )
                .await
            }
            (None, None) => None,
        };
        let shown = AccountProfile {
            display_name: profile.display_name,
            avatar_url,
        };
        let mut known = locked(&self.profile);
        let changed = known.as_ref().is_none_or(|known| known.shown != shown);

        *known = Some(KnownProfile {
            shown,
            avatar_source: profile.avatar_url,
        });
        drop(known);

        if changed {
            self.changed.notify_waiters();
        }
    }
}
