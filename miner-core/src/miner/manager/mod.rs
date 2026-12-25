mod accounts;
mod channels;
mod feeds;
mod follow_sync;
mod history;
mod import;
mod local_api;
mod login;
mod pause;
mod pins;
mod settings;
mod snapshot;
mod vault;

use std::collections::{HashMap, HashSet, VecDeque};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::join_all;
use jiff::{SignedDuration, Timestamp};
use tokio::sync::{broadcast, oneshot, watch, Mutex, Notify, RwLock};
use tokio_util::sync::CancellationToken;

use super::account::{self, AccountCommand, AccountContext, AccountHandle};
use super::record_event;
use crate::account::SiteAccount;
use crate::api::{
    AccountSignIn, AccountSnapshot, AccountStats, AccountStatus, AccountView, AvailableUpdate,
    BinaryAsset, CatalogResponse, CatalogView, CategoryCount, ChannelsLookupResponse, Command,
    CoreLimits, CreateLocalApiTokenRequest, CreateLocalApiTokenResponse, CreateWebhookRequest,
    CreateWebhookResponse, DropsByCategory, HistoryCurveQuery, HistoryCurveResponse,
    HistoryExportQuery, HistoryExportResponse, HistoryPredictionsQuery, HistoryQuery,
    HistoryResponse, HistoryStatsQuery, HistoryStatsResponse, ImportTokenOutcome,
    ImportTokensFlowStatus, ImportTokensFlowView, InstallKind, Installation,
    JournalPredictionsPage, KickLoginStatus, LocalApiPermission, LocalApiPreset,
    LocalApiTokenExpiry, LocalApiTokenView, LogsQuery, LogsResponse, NotificationPreviewEntry,
    NotificationPreviewRequest, NotificationTarget, NotificationTest, NotificationTestRequest,
    PointsByDay, PredictionExportQuery, PredictionExportResponse, ProxyTestResponse,
    ProxyTestTarget, RegenerateWebhookSecretResponse, RequestsQuery, RequestsResponse,
    SettingsCaller, Snapshot, StreamerMinutes, StreamerPoints, StreamerPredictions, TokenCheck,
    UpdateWebhookRequest, WebhookView, BINARY_ASSET_PREFIX, CHANNELS_LOOKUP_MAX, FOLLOWS_MAX,
    HISTORY_EXPORT_MAX, HISTORY_LIMIT_DEFAULT, HISTORY_LIMIT_MAX, HISTORY_STATS_DAY_CHANNELS_MAX,
    HISTORY_STATS_MAX_SPAN_DAYS, HISTORY_STATS_TOP_MAX, LOGS_LIMIT_DEFAULT, LOGS_LIMIT_MAX,
    REQUESTS_LIMIT_DEFAULT, REQUESTS_LIMIT_MAX, TOKENS_IMPORT_MAX, TOKEN_LINE_MAX_CHARS,
};
use crate::catalog::Catalog;
use crate::config::{AccountSettings, AccountSettingsPatch, GlobalSettings, NoticeKey};
use crate::domain::{BoxArts, Campaign, Channel};
use crate::error::{Error, ErrorCode, Result};
use crate::events::{EventContext, EventKind, MinerEvent, MinerKind, PauseReason};
use crate::kick::settings::WatchIntervalCache;
use crate::kick::{KickClient, KickHttp};
use crate::miner::kick_api::KickApi;
use crate::notifications::Notifier;
use crate::requests::{RequestCursor, RequestFilter, RequestLog};
use crate::store::{
    AccountRecord, AccountSource, Credential, HistoryCurveFilter, HistoryExportFilter,
    HistoryFilter, HistoryStatsFilter, Store, VaultStatus,
};
use miner_kit::feed::{Feed, FeedAnswer};
use miner_kit::local_api::dispatcher::{WebhookChange, WebhookParts, WebhookSource};
use miner_kit::local_api::store::{LocalApiStore, Tokens, WebhookRecord};
use miner_kit::local_api::webhooks::{WebhookSecret, WebhookTarget};
use miner_kit::local_api::{
    Denied, IpAllowlist, LocalToken, NewToken, Permission, Permissions, Preset,
};
use miner_kit::logs::LogFilter;
use miner_kit::predictions::journal::JournalPredictionCursor;
use miner_kit::predictions::PredictionExportFilter;
use miner_kit::server::supervisor::{DiscoveryTokens, MintedToken};
use miner_kit::settings_key::SettingsKey;
use miner_kit::sync::{locked, read_locked, write_locked};
use miner_kit::updates::UpdateAnnouncement;
use miner_kit::vault::{random_salt, SharedVault, Vault, VaultMode};
use miner_kit::view_state::ViewStates;
use miner_kit::whats_new::WhatsNew;
use zeroize::Zeroizing;

const RECENT_EVENTS: usize = 100;
// ! Long enough that a user mashing the button never queues a burst of
// outbound requests, short enough to feel instant on the first try.
const TEST_ACTION_GAP: Duration = Duration::from_secs(5);
const PAUSE_TICK: Duration = Duration::from_secs(30);

fn recent_kinds() -> Vec<EventKind> {
    EventKind::ALL
        .into_iter()
        .filter(|kind| kind.in_recent())
        .collect()
}

fn read_recent(store: &Store) -> Result<Vec<MinerEvent>> {
    let kinds = recent_kinds();
    let filter = HistoryFilter {
        kinds: Some(&kinds),
        ..HistoryFilter::default()
    };

    Ok(store.history(&filter, None, RECENT_EVENTS)?.0)
}

// ! A fresh read of this one account right before the save, so a pause or a settings
// save landing in between (see `Manager::account_settings`) is never clobbered by a
// stale copy of the other fields.
fn complete_one_account_game_entries(
    store: &Store,
    account_id: &str,
    campaigns: &[Campaign],
) -> Option<AccountRecord> {
    let mut record = match store.account(account_id) {
        Ok(Some(record)) => record,
        Ok(None) => return None,
        Err(error) => {
            tracing::warn!(%error, account = %account_id, "category entries not completed");

            return None;
        }
    };

    let settings = &mut record.settings;
    let changed = crate::catalog::complete_category_entries(
        &mut settings.farm.priority_categories,
        campaigns,
    ) | crate::catalog::complete_exclusions(&mut settings.exclusions, campaigns);

    if !changed {
        return None;
    }

    match store.save_account_settings(&record.id, &record.settings) {
        Ok(()) => Some(record),
        Err(error) => {
            tracing::warn!(%error, account = %record.id, "completed category entries not saved");

            None
        }
    }
}

// ! Only used before the manager (and the lock every other account-settings write
// takes, `account_settings`) exists: nothing can race a write yet, so none is needed here.
fn complete_account_game_entries(store: &Store, campaigns: &[Campaign]) -> Vec<AccountRecord> {
    let accounts = match store.accounts() {
        Ok(accounts) => accounts,
        Err(error) => {
            tracing::warn!(%error, "category entries not completed");

            return Vec::new();
        }
    };

    accounts
        .iter()
        .filter_map(|record| complete_one_account_game_entries(store, &record.id, campaigns))
        .collect()
}

// ! Fewer letters would match too much to be worth a request.
pub(crate) const SEARCH_MIN_CHARS: usize = 2;
const SEARCH_MAX_CHARS: usize = 60;

// ! A wide curve span (90 days of 5-minute gains) can hold tens of
// thousands of pure balance rows: thinned below, annotations kept in full.
const CURVE_MAX_BALANCE_POINTS: usize = 2_000;

// ! Keeps every annotated event (a stream going live or offline) whole, and
// decimates the plain balance rows (`PointsEarned`/`PointsSpent`) evenly so
// the line stays representative without shipping every 5-minute tick; the
// first and last balance row of the span are always kept so the curve's
// start and end are exact.
fn thin_curve_events(events: Vec<MinerEvent>) -> Vec<MinerEvent> {
    let is_balance_only =
        |kind: EventKind| matches!(kind, EventKind::PointsEarned | EventKind::PointsSpent);
    let balance_count = events.iter().filter(|e| is_balance_only(e.kind)).count();

    if balance_count <= CURVE_MAX_BALANCE_POINTS {
        return events;
    }

    let stride = balance_count.div_ceil(CURVE_MAX_BALANCE_POINTS);
    let last_balance_index = events.iter().rposition(|e| is_balance_only(e.kind));
    let mut seen = 0usize;

    events
        .into_iter()
        .enumerate()
        .filter(|(index, event)| {
            if !is_balance_only(event.kind) {
                return true;
            }

            let keep = seen.is_multiple_of(stride) || Some(*index) == last_balance_index;
            seen += 1;

            keep
        })
        .map(|(_, event)| event)
        .collect()
}

const HISTORY_PRUNE_EVERY: Duration = Duration::from_secs(3600);
const REQUESTS_MAX_AGE: SignedDuration = SignedDuration::from_secs(365 * 86_400);
const REQUESTS_TICK: Duration = Duration::from_secs(60);
const TASK_STOP_TIMEOUT: Duration = Duration::from_secs(5);
pub(crate) const PASSPHRASE_MIN_CHARS: usize = 8;
const PASSPHRASE_TRIES: u32 = 5;
const PASSPHRASE_PAUSE: Duration = Duration::from_secs(30);
// ! A dispatcher lagging behind this many changes forgets them all at once
// (`WebhookChange::All`): nothing is ever delivered with a stale target.
const WEBHOOK_CHANGES_CAPACITY: usize = 64;
// ! Lets a `Sessions` elsewhere than the HTTP route (the desktop's remote
// access, any future caller) end a token's open streams the moment
// `revoke_local_api_token` runs, without that caller needing a reference to
// it.
const TOKEN_REVOCATIONS_CAPACITY: usize = 64;
const UPDATE_ANNOUNCED_KEY: &str = "update_announced";
const UPDATE_FAILED_KEY: &str = "update_failed";
const FIRST_STARTED_KEY: &str = "first_started_at";
pub const LAST_RUN_VERSION_KEY: &str = "last_run_version";
const STAR_PROMPT_DONE_KEY: &str = "star_prompt_done";
const STAR_PROMPT_AFTER_HOURS: i64 = 48;
const WELCOME_DONE_KEY: &str = "welcome_done";

struct ImportFlow {
    view: ImportTokensFlowView,
    cancel: CancellationToken,
    // ! A `watch`, not a one-shot: every concurrent `cancel_import_tokens`
    // call clones its own receiver off this one and observes the job's
    // own completion, not just whichever caller happened to see the flow
    // first (a `watch` replays its current value to a receiver created
    // after the job already sent it).
    done: watch::Receiver<bool>,
}

// ! Bundled so `finish_login` stays under clippy's argument limit:
// `new_account` only matters for a brand-new account, `existing_patch`
// only when applying a patch over an existing one; `source` always
// applies, see `finish_login`.
struct LoginOutcome<'a> {
    source: AccountSource,
    new_account: AccountSettings,
    existing_patch: Option<&'a AccountSettingsPatch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub account_id: String,
    pub refreshed: bool,
}

// ! Bundled so `run_import` stays under clippy's argument limit.
struct ImportJob {
    flow_id: String,
    tokens: Vec<String>,
    http: Arc<KickHttp>,
    settings: AccountSettingsPatch,
    apply_existing_settings: bool,
    cancel: CancellationToken,
}

// ! What a single line in an import settles to, as distinct from a
// cancellation: the latter must not be recorded as a failed outcome, the
// line goes back to pending instead (see `run_import`).
enum LineOutcome {
    Settled(ImportTokenOutcome),
    Cancelled,
}

enum ImportLineError {
    Cancelled,
    Failed(Error),
}

impl From<Error> for ImportLineError {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

#[derive(Default)]
pub(crate) struct WrongPassphrases {
    count: u32,
    paused_until: Option<tokio::time::Instant>,
}

impl WrongPassphrases {
    pub(crate) fn paused(&self, now: tokio::time::Instant) -> bool {
        self.paused_until.is_some_and(|until| now < until)
    }

    pub(crate) fn record(&mut self, right: bool, now: tokio::time::Instant) {
        if right {
            *self = Self::default();

            return;
        }

        self.count += 1;

        if self.count >= PASSPHRASE_TRIES {
            self.count = 0;
            self.paused_until = Some(now + PASSPHRASE_PAUSE);
        }
    }
}

// ! One session at a time: « Add with Miner Connect » pressed again replaces it
// with a new nonce. `used` is set by the one request its nonce lets in: the
// session stays open (the desktop server listening) while that request asks
// Kick, then closes whatever the answer.
struct KickLoginArming {
    deadline: Timestamp,
    nonce: Zeroizing<String>,
    entrance: KickLoginEntrance,
    epoch: u64,
    used: bool,
}

// ! Where a Miner Connect session was opened, the one door its nonce opens
// again: the desktop app's own `127.0.0.1` server for its window, or the
// dashboard's web server as the browser reached it (its `Host`, and the Home
// Assistant user the Supervisor signed in through ingress). A nonce read
// anywhere else (another address of the same server, another user of the
// same Home Assistant) lets nothing in, like WebAuthn's origin binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KickLoginEntrance {
    Desktop,
    Dashboard {
        host: String,
        ingress_user: Option<String>,
    },
}

// ! What `authenticate_local_api_token` hands back on success: the grant for
// the route being checked, and the token's own identity for the per-token
// session `miner-server` keeps (so revoking that one token, not any other,
// ends its open streams).
pub struct AuthenticatedToken {
    pub id: String,
    pub permissions: Permissions,
    pub expires_at: Option<Timestamp>,
}

pub struct Manager {
    pub store: Store,
    // ! Held for the manager's life: one process per data folder.
    _data_lock: miner_kit::fs::DataDirLock,
    vault: SharedVault,
    site_account: Arc<SiteAccount>,
    // ! Swapped when the default proxy changes: read through `http()` at each use.
    // ! `None` while the default proxy is set but unreadable: nothing that
    // would use it goes out at all, rather than straight from this address.
    http: std::sync::RwLock<Option<Arc<KickHttp>>>,
    install_id: String,
    catalog: Feed<Catalog, Store>,
    box_arts: BoxArts,
    installation: Installation,
    settings: RwLock<GlobalSettings>,
    accounts: Mutex<HashMap<String, AccountHandle>>,
    // ! Shared by every writer of an account's settings (a login, a pause, a settings
    // save, the catalogue's category completion): each re-reads the account fresh under
    // this lock, writes back and hands the copy to the running account before letting
    // go, so none of them can clobber another's change with a stale copy, in the store
    // or in the running account.
    account_settings: Mutex<()>,
    follow_syncs: follow_sync::FollowSyncs,
    // ! One global settings save at a time: two would each read the current
    // proxies, and the slower one could swap in clients the store no longer
    // names.
    global_settings: Mutex<()>,
    carried_stats: std::sync::Mutex<HashMap<String, AccountStats>>,
    events: broadcast::Sender<MinerEvent>,
    webhook_changes: broadcast::Sender<WebhookChange>,
    notifier: Notifier,
    import: Mutex<Option<ImportFlow>>,
    pub changed: Arc<Notify>,
    pub logs: miner_kit::logs::LogBuffer,
    pub requests: RequestLog,
    cancel: CancellationToken,
    recent: std::sync::Mutex<VecDeque<MinerEvent>>,
    start_failures: std::sync::Mutex<HashMap<String, Error>>,
    // ! The version told since the app started; its lock also keeps two checks from telling it twice.
    update_told: std::sync::Mutex<Option<String>>,
    update_available: std::sync::Mutex<Option<AvailableUpdate>>,
    update_checked_at: std::sync::Mutex<Option<Timestamp>>,
    // ! When the "star the repository" window may show; None once it was closed.
    star_prompt_at: std::sync::Mutex<Option<Timestamp>>,
    whats_new: WhatsNew,
    view_states: ViewStates,
    welcome_done: std::sync::atomic::AtomicBool,
    // ! A key derivation takes 64 MiB and a good part of a second: one at a time.
    deriving: Mutex<()>,
    // ! Taken whole by a lock, an unlock and a key switch; shared by whatever
    // seals with the vault or starts an account outside of those (`vault_user`).
    vault_change: RwLock<()>,
    wrong_passphrases: std::sync::Mutex<WrongPassphrases>,
    restarts: std::sync::Mutex<HashMap<String, Arc<Mutex<()>>>>,
    // ! Last broadcast state: compared each tick so an account only gets a
    // journal line on an actual transition, not every tick it stays the same.
    // ! Every running account follows it: an edge reaches each one without a command queued.
    quiet_window: watch::Sender<bool>,
    drop_ready: watch::Sender<crate::config::DropReadyNotice>,
    proxy_test_at: std::sync::Mutex<Option<tokio::time::Instant>>,
    // ! One gate per target: testing Discord does not block Telegram.
    notification_test_at: std::sync::Mutex<HashMap<NotificationTarget, tokio::time::Instant>>,
    // ! See `single_flight`.
    check_token_busy: std::sync::Mutex<bool>,
    // ! Opened by `arm_kick_login`, closed by `disarm_kick_login` or the
    // one `finish_kick_login` its nonce lets in: see both for the lifecycle.
    kick_login: std::sync::Mutex<Option<KickLoginArming>>,
    // ! The account `finish_kick_login` just landed (new or a re-auth of
    // one already known), cleared by the next `arm_kick_login`: unlike
    // "disarmed before its own deadline", nothing else sets this, so the
    // dialog reads success from it instead of from arming/disarm timing.
    kick_login_completed: std::sync::Mutex<Option<SignedIn>>,
    // ! Moves at each arming and disarming: a sign-in the extension sent
    // into one session never completes another.
    kick_login_epoch: std::sync::atomic::AtomicU64,
    // ! The local API's own tokens, hashed with a key separate from the
    // vault: never sealed, so they stay usable while the vault is locked.
    local_api_tokens: Tokens,
    token_revocations: broadcast::Sender<String>,
}

impl Manager {
    pub fn open(
        data_dir: &Path,
        logs: miner_kit::logs::LogBuffer,
        installation: Installation,
        api_url: url::Url,
    ) -> Result<Arc<Self>> {
        miner_kit::logs::log_panics();

        miner_kit::fs::private_dir(data_dir).map_err(|error| Error::Storage(error.to_string()))?;

        let data_lock = miner_kit::fs::lock_data_dir(data_dir)
            .map_err(|error| Error::Storage(error.to_string()))?;
        let store = Store::open(data_dir)?;
        let (settings, opened) = store.load_global_settings()?;
        let local_api_tokens =
            Tokens::open(&store.dir).map_err(|error| Error::Storage(error.to_string()))?;
        let welcome_done = store.get_setting(WELCOME_DONE_KEY)?.is_some();

        // ! Drawn once, then kept: the installation stays the same across
        // restarts and updates.
        let install_id = match store.get_setting("install_id")? {
            Some(id) => id,
            None => {
                let id = miner_kit::ids::random_uuid_v7();
                store.set_setting("install_id", &id)?;
                id
            }
        };
        let last_run = store.get_setting(LAST_RUN_VERSION_KEY)?;
        let whats_new = WhatsNew::open(&store, crate::VERSION, last_run.as_deref())
            .map_err(|error| Error::Storage(error.to_string()))?;

        pins::note_before(&store, last_run.is_some())?;

        let vault: SharedVault = Arc::new(std::sync::RwLock::new(store.open_default_vault()?));

        let catalog: Catalog = miner_kit::feed::cached(&store);
        complete_account_game_entries(&store, &catalog.campaigns);
        let box_arts = BoxArts::default();
        box_arts.remember_categories(catalog.campaigns.iter().flat_map(Campaign::played));
        let recent = read_recent(&store)?;
        let follow_syncs = follow_sync::FollowSyncs::open(&store)?;
        let (events, _) = broadcast::channel(512);
        let changed = Arc::new(Notify::new());
        let cancel = CancellationToken::new();
        let requests = crate::requests::log(Some(store.clone()));
        let http = (!opened.unreadable.contains(&"default_proxy"))
            .then(|| shared_http(&settings.default_proxy, &requests))
            .transpose()?;
        let mut account_config = crate::account::config(api_url, installation.kind, &install_id);

        account_config.route = start_account_route(
            &settings.account_proxy,
            opened.unreadable.contains(&"account_proxy"),
        );

        let site_account = crate::account::link(
            account_config,
            installation.kind,
            &store,
            vault.clone(),
            changed.clone(),
        )?;
        let catalog = Feed::new(
            catalog,
            crate::catalog::catalog_client(requests.clone(), &site_account)?,
            Arc::new(store.clone()),
            changed.clone(),
        );

        Ok(Arc::new(Self {
            notifier: Notifier::new(&settings, requests.clone(), installation.kind)?,
            store,
            _data_lock: data_lock,
            vault,
            http: std::sync::RwLock::new(http.map(Arc::new)),

            install_id,
            catalog,
            box_arts,
            site_account,
            installation,
            drop_ready: watch::Sender::new(settings.notifications.drop_ready),
            settings: RwLock::new(settings),
            accounts: Mutex::new(HashMap::new()),
            account_settings: Mutex::new(()),
            follow_syncs,
            global_settings: Mutex::new(()),
            carried_stats: std::sync::Mutex::new(HashMap::new()),
            events,
            webhook_changes: broadcast::channel(WEBHOOK_CHANGES_CAPACITY).0,
            import: Mutex::new(None),
            changed,
            logs,
            requests,
            cancel,
            recent: std::sync::Mutex::new(recent.into()),
            start_failures: std::sync::Mutex::new(HashMap::new()),
            update_told: std::sync::Mutex::new(None),
            update_available: std::sync::Mutex::new(None),
            update_checked_at: std::sync::Mutex::new(None),
            star_prompt_at: std::sync::Mutex::new(None),
            whats_new,
            view_states: ViewStates::new(),
            welcome_done: std::sync::atomic::AtomicBool::new(welcome_done),
            deriving: Mutex::new(()),
            vault_change: RwLock::new(()),
            wrong_passphrases: std::sync::Mutex::new(WrongPassphrases::default()),
            restarts: std::sync::Mutex::new(HashMap::new()),
            quiet_window: watch::Sender::new(false),
            proxy_test_at: std::sync::Mutex::new(None),
            notification_test_at: std::sync::Mutex::new(HashMap::new()),
            check_token_busy: std::sync::Mutex::new(false),
            kick_login: std::sync::Mutex::new(None),
            kick_login_completed: std::sync::Mutex::new(None),
            kick_login_epoch: std::sync::atomic::AtomicU64::new(0),
            local_api_tokens,
            token_revocations: broadcast::channel(TOKEN_REVOCATIONS_CAPACITY).0,
        }))
    }

    pub async fn start(self: &Arc<Self>) {
        if let Err(e) = self.plan_star_prompt() {
            tracing::debug!(error = %e, "star prompt date not read");
        }

        let event_receiver = self.events.subscribe();

        if let Err(e) = self.note_version(crate::VERSION) {
            tracing::debug!(error = %e, "version change not read");
        }

        let this = self.clone();
        tokio::spawn(async move { this.catalog_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.follow_sync_loop().await });

        let this = self.clone();
        tokio::spawn(async move { this.event_loop(event_receiver).await });

        // ! Seeded before the pause loop or any account spawns: otherwise its
        // first tick can see a false->true transition mid-window at restart
        // and journal "Paused" for whichever accounts already spawned by
        // then, depending on timing.
        self.quiet_window
            .send_replace(self.quiet_window_now().await);

        let this = self.clone();
        tokio::spawn(async move { this.pause_loop().await });

        if read_locked(&self.vault).is_some() {
            self.activate_site_account().await;
            self.spawn_all_accounts().await;
        }
    }

    async fn activate_site_account(self: &Arc<Self>) {
        let fetched_at = self.catalog.state.read().await.fetched_at;
        let accounts = Arc::new(LiveAccounts(Arc::downgrade(self)));

        self.site_account
            .activate(&self.cancel, fetched_at, accounts);
    }

    // ! Read from the stored settings and the tasks' last snapshots: the live
    // status never waits on an account's own loop. An unreadable store is an
    // error, never an installation without accounts.
    async fn live_accounts(
        &self,
        detail: miner_kit::account::status::Detail,
    ) -> std::result::Result<
        Vec<miner_kit::account::status::AccountStatus>,
        miner_kit::account::status::SourceError,
    > {
        let records = self.store.accounts()?;
        let unlocked = self.vault_status().await.unlocked;
        let now = Timestamp::now();
        let (shown, quiet_until) = {
            let settings = self.settings.read().await;

            (
                self.shown_status(&settings, unlocked, now),
                settings.quiet_window.ends_after(now),
            )
        };
        let handles = self.accounts.lock().await;

        Ok(records
            .iter()
            .map(|record| {
                let handle = handles.get(&record.id);
                let snapshot = handle.map(|handle| handle.snapshot.borrow());
                let sheet = handle.map(|handle| handle.sheet.borrow());
                let (status, problem, slots) = match &snapshot {
                    Some(account) => (
                        shown.task_status(account.status, &record.settings),
                        account.problem,
                        &account.slots[..],
                    ),
                    None => {
                        let (status, problem) = shown.taskless(&record.id);

                        (status, problem, &[][..])
                    }
                };
                let sheet = (detail == miner_kit::account::status::Detail::Sheets
                    && record.settings.sync_account)
                    .then(|| sheet.as_deref().cloned().unwrap_or_default());

                crate::account::live_account(crate::account::LiveRead {
                    id: &record.id,
                    login: &record.login,
                    settings: &record.settings,
                    status,
                    problem,
                    quiet_until,
                    now,
                    slots,
                    sheet,
                })
            })
            .collect())
    }

    pub async fn shutdown(&self) {
        self.cancel.cancel();

        let handles: Vec<AccountHandle> =
            self.accounts.lock().await.drain().map(|(_, h)| h).collect();

        join_all(handles.into_iter().map(stop_task)).await;
        self.site_account.deactivate().await;
        self.notifier.shutdown();
        self.requests.flush();
        self.store.checkpoint();
    }

    pub fn subscribe(&self) -> broadcast::Receiver<MinerEvent> {
        self.events.subscribe()
    }

    pub fn subscribe_webhook_changes(&self) -> broadcast::Receiver<WebhookChange> {
        self.webhook_changes.subscribe()
    }

    // ! Every `Sessions` that wants a revoked token's open streams ended at
    // once, whichever server minted or holds them.
    pub fn subscribe_token_revocations(&self) -> broadcast::Receiver<String> {
        self.token_revocations.subscribe()
    }

    pub fn install_kind(&self) -> InstallKind {
        self.installation.kind
    }

    // ! The server's dashboard has a public address: the notification webhook no longer reaches
    // the local network unless the user allows it.
    pub fn set_public_dashboard(&self, public: bool) {
        self.notifier.set_public_dashboard(public);
    }

    pub fn install_id(&self) -> &str {
        &self.install_id
    }
}

impl WebhookSource for Manager {
    type Event = MinerEvent;

    fn event_kind(event: &MinerEvent) -> &str {
        event.kind.as_str()
    }

    fn subscribe_events(&self) -> broadcast::Receiver<MinerEvent> {
        self.subscribe()
    }

    fn subscribe_webhook_changes(&self) -> broadcast::Receiver<WebhookChange> {
        self.webhook_changes.subscribe()
    }

    fn webhook_targets_for(&self, kind: &str) -> Vec<WebhookParts> {
        Manager::webhook_targets_for(self, kind)
    }

    fn webhook_target_by_id(&self, id: &str) -> Option<WebhookParts> {
        Manager::webhook_target_by_id(self, id)
    }
}

// ! Home Assistant discovery mints a read-only, never-expiring token and
// keeps its sealed secret beside the Supervisor's message.
impl DiscoveryTokens for Manager {
    type Error = Error;

    fn settings_key(&self) -> &SettingsKey {
        self.store.settings_key()
    }

    fn token_matches(&self, id: &str, secret: &str) -> Result<bool> {
        Ok(self.local_api_tokens.holds(&self.store, id, secret)?)
    }

    fn mint_read_only(&self, name: &str) -> Result<MintedToken> {
        let created = self.create_local_api_token(CreateLocalApiTokenRequest {
            name: name.to_owned(),
            preset: Some(LocalApiPreset::ReadOnly),
            permissions: Vec::new(),
            allowlist: Vec::new(),
            expiry: LocalApiTokenExpiry::Never,
        })?;

        Ok(MintedToken {
            id: created.token.id,
            secret: created.secret,
        })
    }

    fn revoke_if_present(&self, id: &str) -> Result<()> {
        if self.local_api_tokens.revoke(&self.store, id)?.is_some() {
            let _ = self.token_revocations.send(id.to_owned());
        }

        Ok(())
    }
}

// ! A misspelt name would subscribe to nothing, silently.
fn known_event_names(events: &[String]) -> Result<()> {
    match events
        .iter()
        .find(|name| EventKind::from_name(name).is_none())
    {
        Some(unknown) => Err(Error::InvalidRequest(format!("unknown event {unknown:?}"))),
        None => Ok(()),
    }
}

fn local_api_token_view(token: LocalToken) -> LocalApiTokenView {
    let preset = Preset::matching(token.permissions).map(LocalApiPreset::from_preset);

    LocalApiTokenView {
        id: token.id,
        name: token.name,
        permissions: token
            .permissions
            .iter()
            .map(LocalApiPermission::from_permission)
            .collect(),
        preset,
        allowlist: token
            .allowlist
            .entries()
            .iter()
            .map(ToString::to_string)
            .collect(),
        created_at: token.created_at,
        expires_at: token.expires_at,
        last_used_at: token.last_used_at,
    }
}

fn webhook_view(record: WebhookRecord) -> WebhookView {
    WebhookView {
        id: record.id,
        url: record.url,
        events: record.events,
        enabled: record.enabled,
        allow_private: record.allow_private,
        created_at: record.created_at,
    }
}

// ! A plain channel lookup carries no live category (that only comes from
// the campaign-scoped `category_livestreams`/catalogue views): shown as
// offline unless `livestream` says otherwise.
fn to_domain_channel(channel: crate::kick::channels::Channel) -> Channel {
    let live = channel.livestream.as_ref().is_some_and(|live| live.is_live);

    Channel {
        id: channel.slug.clone(),
        login: channel.slug,
        display_name: channel.username,
        avatar_url: channel.avatar_url,
        live,
        broadcast_id: channel.livestream.as_ref().map(|live| live.id.to_string()),
        viewers: channel
            .livestream
            .as_ref()
            .map(|live| u64::from(live.viewers)),
        title: channel
            .livestream
            .as_ref()
            .and_then(|live| live.title.clone()),
        category: channel
            .livestream
            .and_then(|live| live.category)
            .map(|category| crate::domain::Category {
                id: category.id,
                name: category.name,
                slug: category.slug,
                box_art_url: category.art_url,
            }),
    }
}

// ! A gate shared by every test-before-saving action: a button mashed fast
// waits instead of sending another round-trip with the typed secret.
fn check_test_rate_limit(gate: &std::sync::Mutex<Option<tokio::time::Instant>>) -> Result<()> {
    let mut last = locked(gate);
    let now = tokio::time::Instant::now();

    if last.is_some_and(|at| now.duration_since(at) < TEST_ACTION_GAP) {
        return Err(Error::ActionRateLimited);
    }

    *last = Some(now);

    Ok(())
}

// ! One check in flight at a time: a second one (another tab, a race) is
// refused instead of paced behind a fixed delay: the caller already walks
// a whole list one line at a time on its own.
fn single_flight(gate: &std::sync::Mutex<bool>) -> Result<SingleFlightGuard<'_>> {
    let mut busy = locked(gate);

    if *busy {
        return Err(Error::ActionRateLimited);
    }

    *busy = true;

    Ok(SingleFlightGuard(gate))
}

struct SingleFlightGuard<'a>(&'a std::sync::Mutex<bool>);

impl Drop for SingleFlightGuard<'_> {
    fn drop(&mut self) {
        *locked(self.0) = false;
    }
}

// ! One slot per `NotificationTarget`: testing Discord does not block
// Telegram or the webhook.
fn check_notification_test_rate_limit(
    gate: &std::sync::Mutex<HashMap<NotificationTarget, tokio::time::Instant>>,
    target: NotificationTarget,
) -> Result<()> {
    let mut gate = locked(gate);
    let now = tokio::time::Instant::now();

    if gate
        .get(&target)
        .is_some_and(|at| now.duration_since(*at) < TEST_ACTION_GAP)
    {
        return Err(Error::ActionRateLimited);
    }

    gate.insert(target, now);

    Ok(())
}

fn validate_pause_until(until: Option<Timestamp>, now: Timestamp) -> Result<()> {
    if until.is_some_and(|until| until <= now) {
        return Err(Error::InvalidRequest(
            "the pause deadline must be in the future".into(),
        ));
    }

    Ok(())
}

// ! Built from a stored `DROP_CLAIMED` event for the CSV export: the row a
// spreadsheet shows, not wire-shaped for the API on its own (see
// `HistoryExportResponse`, which already holds the finished CSV text).
struct ClaimedDropRow {
    at: Timestamp,
    account_login: String,
    // ! Empty when the stored event predates the field, or the campaign's category was unknown.
    category: String,
    campaign: String,
    drop: String,
    minutes: Option<u32>,
    mining_type: &'static str,
}

fn claimed_drops_csv(rows: &[ClaimedDropRow]) -> String {
    let mut csv = String::from(miner_kit::text::CSV_BOM);
    csv.push_str("Date,Account,Category,Campaign,Drop,Minutes,Mining type\r\n");

    for row in rows {
        let at = row.at.to_string();
        let minutes = row.minutes.map(|minutes| minutes.to_string());

        miner_kit::text::push_csv_row(
            &mut csv,
            [
                at.as_str(),
                row.account_login.as_str(),
                row.category.as_str(),
                row.campaign.as_str(),
                row.drop.as_str(),
                minutes.as_deref().unwrap_or_default(),
                row.mining_type,
            ],
        );
    }

    csv
}

// ! The product site gets the account proxy, or nothing: unreadable (a key from
// another backup) or refused, every request to kick-alerts.com stays blocked
// rather than going out direct from this address.
fn start_account_route(proxy: &str, unreadable: bool) -> miner_kit::account::Route {
    use miner_kit::account::Route;

    if unreadable {
        tracing::warn!("the account proxy cannot be read: nothing goes to kick-alerts.com until it is set again");

        return Route::Blocked;
    }

    let proxy = proxy.trim();

    if proxy.is_empty() {
        return Route::Direct;
    }

    match crate::kick::http::parse_proxy(proxy) {
        Ok(proxy) => Route::proxy(proxy),
        Err(error) => {
            tracing::warn!(%error, "account proxy rejected: nothing goes to kick-alerts.com until it is fixed");

            Route::Blocked
        }
    }
}

// ! A proxy the client refuses leaves these requests direct, rather than
// failing every sign-in and lookup.
fn shared_http(proxy: &str, requests: &RequestLog) -> Result<KickHttp> {
    KickHttp::new(Some(proxy), requests.clone()).or_else(|error| {
        tracing::warn!(%error, "default proxy rejected, continuing without it");
        KickHttp::new(None, requests.clone())
    })
}

// ! A refused proxy is reported as invalid, not swallowed into a different
// error: the setting that caused it is what the user must fix.
fn proxied_http(proxy: Option<&str>, requests: &RequestLog) -> Result<KickHttp> {
    KickHttp::new(proxy, requests.clone()).map_err(|error| match (error, proxy) {
        (Error::InvalidProxy(why), _) => Error::InvalidProxy(why),
        (other, Some(_)) => Error::InvalidProxy(other.to_string()),
        (other, None) => other,
    })
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| Error::Storage(error.to_string()))?
}

fn request_filter(query: &RequestsQuery) -> RequestFilter<'_> {
    RequestFilter {
        account_ids: query.account_ids.as_deref(),
        kinds: query.kinds.as_deref(),
        errors_only: query.errors_only.unwrap_or(false),
    }
}

fn within_lookup_max(count: usize) -> Result<()> {
    if count > CHANNELS_LOOKUP_MAX {
        return Err(Error::InvalidRequest(format!(
            "{count} channels, at most {CHANNELS_LOOKUP_MAX}"
        )));
    }

    Ok(())
}

fn within_token_line_max(line: &str) -> Result<()> {
    if line.chars().nth(TOKEN_LINE_MAX_CHARS).is_some() {
        return Err(Error::InvalidToken);
    }

    Ok(())
}

// ! Two tasks of one account must never run together: both would open
// viewer sockets with the same session.
async fn stop_task(handle: AccountHandle) {
    handle.cancel.cancel();

    let mut task = handle.task;

    if tokio::time::timeout(TASK_STOP_TIMEOUT, &mut task)
        .await
        .is_err()
    {
        tracing::info!(account = %handle.id, "account task still busy after the stop timeout, aborted");

        task.abort();

        let _ = task.await;
    }
}

struct LiveAccounts(std::sync::Weak<Manager>);

impl miner_kit::account::status::StatusSource for LiveAccounts {
    fn accounts(
        &self,
        detail: miner_kit::account::status::Detail,
    ) -> miner_kit::account::status::StatusFuture<'_> {
        Box::pin(async move {
            match self.0.upgrade() {
                Some(manager) => manager.live_accounts(detail).await,
                None => Err("the miner has stopped".into()),
            }
        })
    }
}

fn history_page_from(store: &Store, query: &HistoryQuery) -> Result<HistoryResponse> {
    let limit = query
        .limit
        .unwrap_or(HISTORY_LIMIT_DEFAULT)
        .clamp(1, HISTORY_LIMIT_MAX) as usize;
    let filter = HistoryFilter {
        account_ids: query.account_ids.as_deref(),
        category: query.category,
        kinds: query.kinds.as_deref(),
    };
    let (events, next_before_id) = store.history(&filter, query.before_id, limit)?;

    Ok(HistoryResponse {
        events,
        next_before_id,
    })
}

fn predictions_export_from(
    store: &Store,
    query: &PredictionExportQuery,
) -> Result<PredictionExportResponse> {
    let filter = PredictionExportFilter {
        account_ids: query.account_ids.as_deref(),
        channels: query.channels.as_deref(),
        since: query.since,
        until: query.until,
    };
    let mut records = store.predictions(&filter, HISTORY_EXPORT_MAX + 1)?;
    let truncated = records.len() > HISTORY_EXPORT_MAX;

    records.truncate(HISTORY_EXPORT_MAX);

    Ok(PredictionExportResponse {
        content: miner_kit::predictions::render(&records, query.format)?,
        predictions: records.len() as u32,
        truncated,
    })
}

fn history_predictions_from(
    store: &Store,
    query: &HistoryPredictionsQuery,
) -> Result<JournalPredictionsPage> {
    let limit = query
        .limit
        .unwrap_or(HISTORY_LIMIT_DEFAULT)
        .clamp(1, HISTORY_LIMIT_MAX) as usize;
    let before = match (query.before_at, query.before_row) {
        (Some(before_at), Some(before_row)) => Some(JournalPredictionCursor {
            before_at,
            before_row,
        }),
        (None, None) => None,
        _ => {
            return Err(Error::InvalidRequest(
                "before_at and before_row come together".to_owned(),
            ))
        }
    };

    store.journal_predictions(query.account_ids.as_deref(), before, limit)
}

fn history_export_from(store: &Store, query: &HistoryExportQuery) -> Result<HistoryExportResponse> {
    let filter = HistoryExportFilter {
        account_ids: query.account_ids.as_deref(),
    };
    let events = store.claimed_drops(&filter, HISTORY_EXPORT_MAX)?;
    let rows: Vec<ClaimedDropRow> = events
        .iter()
        .map(|event| ClaimedDropRow {
            at: event.at,
            account_login: event.account_login.clone(),
            category: event.context.category.clone().unwrap_or_default(),
            campaign: event.context.campaign_name.clone().unwrap_or_default(),
            drop: event.context.drop_name.clone().unwrap_or_default(),
            minutes: event.context.required,
            mining_type: event
                .context
                .miner
                .map(MinerKind::export_name)
                .unwrap_or_default(),
        })
        .collect();
    let csv = claimed_drops_csv(&rows);
    let (category_counts, total) = store.claimed_drops_counts(&filter)?;
    let mut counts: Vec<CategoryCount> = category_counts
        .into_iter()
        .map(|(category, count)| CategoryCount { category, count })
        .collect();

    counts.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.category.cmp(&b.category))
    });

    Ok(HistoryExportResponse {
        csv,
        counts,
        truncated: total > rows.len() as u64,
    })
}
