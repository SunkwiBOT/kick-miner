mod bets;
mod betting;
mod breaks;
mod channels;
mod chat;
mod claims;
mod gamification;
mod gone;
mod milestones;
mod points;
mod progress;
mod ready;
mod registry;
mod reward_hold;
mod session;
mod setaside;
mod shared_stats;
mod sheet;
mod slots;
mod snapshot;
mod unlinked;

pub(crate) use gone::store_key as gone_channels_key;
pub(crate) use ready::store_key as ready_drops_key;
pub(crate) use reward_hold::store_key as reward_hold_key;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use tokio::sync::{broadcast, mpsc, oneshot, watch, RwLock};
use tokio_util::sync::CancellationToken;

use super::kick_api::KickApi;
use super::record_event;
use crate::api::{
    AccountSnapshot, AccountStats, AccountStatus, ChallengeView, GamificationView,
    ReachedMilestone, SlotView, StreamerView, WatchSocketHost, FOLLOWS_MAX,
};
use crate::catalog::Catalog;
use crate::config::{AccountSettings, ExclusionList, ExclusionSide, StreamerSettings};
use crate::domain::{BoxArts, Campaign, Channel, PointsState};
use crate::drops_api;
use crate::error::{Error, ErrorCode, Result};
use crate::events::{EventContext, EventKind, MinerEvent, MinerKind, Notice, StopReason};
use crate::kick::chat::{Chat, ChatMention};
use crate::kick::drops::{ClaimOutcome, DropProgress};
use crate::kick::http::KickHttp;
use crate::kick::settings::WatchIntervalCache;
use crate::kick::viewer_socket::ViewerEvent;
use crate::kick::KickClient;
use crate::scheduler::{
    self, ExcludedBy, IdleReason, LeftOutCampaign, PausedStreamer, PointsPause, QueueItem,
    SlotPurpose, SlotPurposeKind, StreamerState, WatchTier,
};
use crate::store::{AccountRecord, AccountSource, Credential, Store};
use miner_kit::account::site_events::{
    ActionEvent, ActionReason, CampaignEvent, PointsGainEvent, PointsGainReason, SiteEventDetail,
};

use miner_kit::account::sheet::AccountSheet;
use miner_kit::balances::KeptBalances;
use miner_kit::channel_breaks::{self, ChannelBreaks};
use miner_kit::clock::Sleep;
use miner_kit::predictions::{BettingDesk, StrategyResult};
use miner_kit::read_retry::{AccountRead, FailingRead};
use miner_kit::ready_drops::ReadyDrops;
use miner_kit::sync::sleep_until_some;
use registry::{ClaimRegistry, RefusalKind};
use reward_hold::RewardHold;

type ReadRetry = miner_kit::read_retry::ReadRetry<ErrorCode>;

const TICK: Duration = miner_kit::read_retry::PASS;
const SESSION_PROBE_INTERVAL: Duration = Duration::from_secs(15 * 60);
// ! The account's own name and picture, from the session probe, are taken again at start, at
// each « Refresh the account now » and otherwise once a day.
const PROFILE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const CHANNELS_INTERVAL: Duration = Duration::from_secs(90);
// ! Two accounts read the same channel's change at most a channel read and a pass's phase and
// drift apart.
pub(crate) const STREAM_CHANGE_SPREAD: Duration =
    CHANNELS_INTERVAL.saturating_add(TICK.saturating_mul(2));
const PROGRESS_ACTIVE_INTERVAL: Duration = Duration::from_secs(60);
const PROGRESS_IDLE_INTERVAL: Duration = Duration::from_secs(5 * 60);
// ! A read asked by hand waits this long after the last one: clicks never turn into a burst of
// progress reads Kick could throttle.
const INVENTORY_MANUAL_GAP: jiff::SignedDuration = jiff::SignedDuration::from_mins(1);
const GAMIFICATION_INTERVAL: Duration = Duration::from_secs(5 * 60);
const POINTS_INTERVAL: Duration = Duration::from_secs(5 * 60);
const FOLLOWS_INTERVAL: Duration = Duration::from_secs(30 * 60);
// ! How often the live followed channels are read: the reading stops
// `SPARE_READS` channels after the account's slots could all be filled.
const FOLLOWED_LIVE_INTERVAL: Duration = Duration::from_secs(5 * 60);
const SPARE_READS: usize = 3;
// ! How many followed channels one choice of the channel watched for XP reads.
const XP_FOLLOWS_TRIED: usize = 10;
// ! How many channels one look for a live one reads at most, among the followed ones or those a
// campaign allows: Kick has no batch read, so each is one request. Fewer for a campaign: every
// campaign of every account looks at the same time while the catalogue is down, and the next look
// goes on from there.
const CHANNEL_READS_MAX: usize = 50;
const ALLOWED_READS_MAX: usize = 10;
const REFUSAL_RECHECK_GAP: Duration = Duration::from_secs(60);
// ! Minutes of watch time Kick credited to a campaign's watch without its own
// progress counter moving, before it is set aside for the account.
const PROGRESS_STALL_MINUTES: u32 = 30;
// ! A Drop channel without any credited progress for this long gives way to
// another live channel of the campaign, kept out for the cooldown, like
// Twitch: the campaign itself is only set aside at `PROGRESS_STALL_MINUTES`,
// after every live channel had its turn.
const CHANNEL_STALL_MINUTES: u32 = 10;
const CHANNEL_COOLDOWN: SignedDuration = SignedDuration::from_secs(30 * 60);
// ! A channel said live whose live cannot be found for this long is left for another one.
const UNWATCHABLE_AFTER: Duration = Duration::from_secs(CHANNEL_STALL_MINUTES as u64 * 60);
// ! Failures of a slot's watch in a row, nothing credited in between, before the account
// shows it as its problem: one failure is a hiccup the backoff absorbs.
const WATCH_SOCKET_FAILURES_MAX: u32 = 3;
// ! How long a set-aside campaign waits before it is tried again.
const SET_ASIDE_RETRY: SignedDuration = SignedDuration::from_secs(6 * 3600);
// ! Kick never names which session holds its "watched alone" credit the way
// Twitch's drop session answer does: the account itself watching this
// Drop's stream elsewhere looks identical to a real stall. The first
// set-aside retries soon, in case that is all it was; only a second one in
// a row waits the full, normal retry.
const SET_ASIDE_FIRST_RETRY: SignedDuration = SignedDuration::from_secs(30 * 60);
// ! A campaign ending within this window is tried again sooner, so the full
// wait does not eat the little time it has left.
const SET_ASIDE_ENDING_SOON: SignedDuration = SignedDuration::from_secs(24 * 3600);
const SET_ASIDE_RETRY_ENDING_SOON: SignedDuration = SignedDuration::from_secs(3600);
// ! How many of the most-viewed live channels one lookup returns: the idle
// watch's last resort, and a campaign's own channels when the catalogue
// has no fresh list for it.
const LIVE_LOOKUP_LIMIT: u32 = 10;

#[derive(Debug)]
pub enum AccountCommand {
    // ! « Refresh the account now »: everything the account reads at start, read again.
    Refresh,
    RefreshInventory(oneshot::Sender<Result<()>>),
    // ! A new campaign list: the account's own reads are left alone.
    CatalogChanged,
    ClaimDrop(String, oneshot::Sender<Result<()>>),
    Session(oneshot::Sender<Result<()>>),
    ChangeChannel(String, oneshot::Sender<Result<()>>),
    ResumeBetting(String, oneshot::Sender<Result<()>>),
    RestartVirtualStrategy {
        strategy_id: String,
        reply: oneshot::Sender<Result<()>>,
    },
}

enum Wake {
    Bets,
    Settings(Box<AccountSettings>),
    QuietWindow(bool),
    Command(AccountCommand),
    ViewerEvent(u64, ViewerEvent),
    Mention(ChatMention),
    Tick,
}

pub struct AccountHandle {
    pub id: String,
    pub commands: mpsc::Sender<AccountCommand>,
    // ! The latest saved settings win: a save never waits behind an account busy in a long pass.
    pub settings: watch::Sender<AccountSettings>,
    pub snapshot: watch::Receiver<AccountSnapshot>,
    // ! What the site's sheet tells of the account, kept only while it syncs.
    pub sheet: watch::Receiver<AccountSheet>,
    pub cancel: CancellationToken,
    pub task: tokio::task::JoinHandle<()>,
    pub client: KickClient,
}

pub(super) struct ActiveSlot {
    pub(super) channel: Channel,
    pub(super) purpose: SlotPurpose,
    pub(super) since: Timestamp,
    pub(super) channel_id: u64,
    pub(super) cancel: CancellationToken,
    // ! Failures of its watch since it was last credited.
    pub(super) socket_failures: u32,
    // ! Since when Kick names no live for it, not credited since.
    pub(super) no_live_since: Option<tokio::time::Instant>,
    // ! Watch time credited by tracking frames but not yet shared: the
    // stats count whole minutes, a frame may be shorter.
    pub(super) unshared_seconds: u64,
    // ! Another live channel would take its place.
    pub(super) replaceable: bool,
}

impl ActiveSlot {
    fn matches_broadcast(&self, channel: &Channel) -> bool {
        channel
            .broadcast_id
            .as_ref()
            .is_none_or(|id| self.channel.broadcast_id.as_ref() == Some(id))
    }
}

pub struct AccountContext {
    pub store: Store,
    pub http: Arc<KickHttp>,
    pub catalog: Arc<RwLock<Catalog>>,
    pub box_arts: BoxArts,
    pub spread_rank: usize,
    pub events: broadcast::Sender<MinerEvent>,
    pub stats: AccountStats,
    pub watch_intervals: Arc<WatchIntervalCache>,
    // ! The global quiet window's state, never persisted on the account: read at spawn, so a
    // freshly spawned account never runs a first pass in it, then followed as it changes.
    pub quiet_window: watch::Receiver<bool>,
    // ! The window itself, as the settings have it: a campaign's time left is counted around it.
    pub quiet_hours: watch::Receiver<crate::config::QuietWindowSettings>,
    // ! Whether the user's messages tell each Drop ready to claim, or whole campaigns.
    pub drop_ready: watch::Receiver<crate::config::DropReadyNotice>,
    pub site_account: Arc<crate::account::SiteAccount>,
    // ! The device's clock against Kick's: one for every account.
    pub clock: &'static miner_kit::clock::Clock,
    pub sleeps: Arc<miner_kit::clock::Sleeps>,
    // ! The bets of every account of the app: one for all of them.
    pub own_bets: Arc<miner_kit::predictions::OwnBets>,
    pub logs: miner_kit::logs::LogBuffer,
}

// ! What an account keeps over restarts as one setting each: unreadable, it starts over.
struct Kept<'a> {
    store: &'a Store,
    login: &'a str,
}

impl Kept<'_> {
    fn read<S: serde::de::DeserializeOwned + Default>(&self, key: &str, what: &str) -> S {
        self.store
            .get_setting(key)
            .map_err(|error| error.to_string())
            .and_then(|stored| {
                stored.map_or(Ok(S::default()), |text| {
                    serde_json::from_str(&text).map_err(|error| error.to_string())
                })
            })
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "{what} could not be read");

                S::default()
            })
    }
}

struct AccountMiner<T> {
    id: String,
    login: String,
    display_name: String,
    avatar_url: Option<String>,
    source: AccountSource,
    // ! As farmed: an excluded channel of the list is off.
    settings: AccountSettings,
    // ! The channels of the list turned on by the user, off in `settings` for being excluded.
    excluded_on: HashSet<String>,
    context: AccountContext,
    client: T,
    status: AccountStatus,
    problem: Option<ErrorCode>,
    reported: HashSet<ErrorCode>,
    noticed: HashMap<ErrorCode, u64>,
    // ! Campaigns already told as not farmed until their game account is linked.
    unlinked_told: HashSet<String>,
    ready_drops: ReadyDrops,
    // ! « No such channel » answers in a row, by login; the listed ones confirmed so were told.
    missing_channels: HashMap<String, u8>,
    gone_channels: BTreeSet<String>,
    // ! Why nothing is credited: the viewer socket does not hold, or the live it would watch cannot
    // be read. Kept until watch time is credited again.
    watch_socket_problem: Option<ErrorCode>,
    // ! What the Journal was last told of the socket: a live left unread in between tells nothing.
    watch_socket_told: Option<ErrorCode>,
    // ! Credited watch time not yet counted in the stats' whole minutes.
    watched_seconds: u64,
    passes: u64,
    stats: AccountStats,
    campaigns: HashMap<String, Campaign>,
    // ! Learned from a claim's own answer, on top of what the account's progress
    // says of a started campaign: kept across catalogue refreshes until the link
    // state changes (a fresh claim or progress says otherwise).
    linked_state: HashMap<String, (bool, Option<String>)>,
    progress: HashMap<(String, String), DropProgress>,
    progress_at: Option<tokio::time::Instant>,
    progress_read_at: Option<Timestamp>,
    session_retry: ReadRetry,
    progress_retry: ReadRetry,
    // ! The last time any campaign's Drop progress moved; `rotate_stalled_channel`
    // compares it against `CHANNEL_STALL_MINUTES`.
    drop_credit_at: Timestamp,
    // ! The last credited progress itself, which a rotation or a new watch never restarts.
    drop_progress_at: Option<Timestamp>,
    sleep_watch: miner_kit::clock::SleepWatch,
    // ! How many of `context.sleeps` were left out of its watches.
    sleeps_seen: usize,
    // ! A channel rotated off a Drop for crediting nothing: kept out of that
    // campaign's live list until the cooldown passes.
    cooled_channels: HashMap<(String, String), Timestamp>,
    // ! By login, channels left for having no live to watch: out of every purpose until then.
    unwatchable: HashMap<String, Timestamp>,
    channel_breaks: ChannelBreaks,
    channels_cache: HashMap<String, Channel>,
    // ! By login: Kick's own chatroom id for the channel, read with it; the chat socket
    // subscribes by this id, never by the channel id itself.
    chatroom_ids: HashMap<String, u64>,
    // ! Kick's own number of each listed channel, by login.
    channel_ids: HashMap<String, u64>,
    // ! The channel each campaign was last watched on: a progress or a claim told once its slot
    // moved on still names its channel.
    campaign_channels: HashMap<String, String>,
    // ! The latest own read of the Drops watch's stream when no listed
    // streamer read covers it: the catalogue alone never ends that watch.
    drops_watch_read: Option<Channel>,
    // ! When this account's own read found a planned stream offline or out of
    // its campaign's category, by login: it outweighs any older list naming
    // it. On the servers' clock, like the lists' own read times.
    refused_reads: HashMap<String, Timestamp>,
    // ! A campaign's live channels read from Kick itself, for the first
    // campaign the catalogue has no fresh list for. Read times on the
    // servers' clock, like the catalogue's.
    category_reads: HashMap<String, drops_api::CampaignChannels>,
    // ! By campaign, where the next lookup of its allowed channels goes on.
    allowed_reads: HashMap<String, usize>,
    idle_checked_at: Option<tokio::time::Instant>,
    channels_at: Option<tokio::time::Instant>,
    channels_retry: ReadRetry,
    streamer_points: HashMap<String, PointsState>,
    points_at: HashMap<String, tokio::time::Instant>,
    // ! Read twice without channel points: a read that failed says nothing.
    points_off: HashSet<String>,
    points_refusals: HashMap<String, u8>,
    gamification: GamificationView,
    gamification_at: Option<tokio::time::Instant>,
    // ! The end of the day whose uncounted streak was last told.
    streak_warned: Option<Timestamp>,
    reward_hold: RewardHold,
    // ! In follow order.
    followed: Vec<String>,
    // ! Those the last read of the follows, or a later one of the channel, said offline.
    followed_off_air: HashSet<String>,
    // ! When the follows were last asked for the XP watch alone, and the read of them it last tried.
    xp_follows_asked_at: Option<tokio::time::Instant>,
    xp_follows_tried: Option<tokio::time::Instant>,
    // ! The balances the points channels are ranked by, as they were when a place was last filled.
    balances: KeptBalances,
    followed_at: Option<tokio::time::Instant>,
    follows_retry: ReadRetry,
    followed_live: Vec<Channel>,
    followed_live_at: Option<tokio::time::Instant>,
    // ! By streamer login, as stored: read once at start, written when one is reached.
    milestones_reached: HashMap<String, Vec<ReachedMilestone>>,
    betting: BettingDesk,
    // ! Why an open prediction has no bet yet, while the bet waits for its conditions: told once
    // it closes.
    held_bets: HashMap<String, bets::HeldBet>,
    // ! By channel, what its virtual strategies have come to.
    strategy_results: Vec<StrategyResult>,
    claims: ClaimRegistry,
    // ! By drop id, from the journal at start, then each claim made here: the inventory's sort by date.
    drop_dates: HashMap<String, Timestamp>,
    set_aside: setaside::SetAside,
    last_queue: Vec<QueueItem>,
    last_left_out: Vec<LeftOutCampaign>,
    // ! The live points channels the last plan left unwatched, as told in the
    // journal: only a change is told again.
    points_paused: Vec<PausedStreamer>,
    own_channel: String,
    own_channel_told: bool,
    snapshot: watch::Sender<AccountSnapshot>,
    sheet: watch::Sender<AccountSheet>,
    slots: Vec<ActiveSlot>,
    viewer_events: mpsc::Receiver<(u64, ViewerEvent)>,
    viewer_events_tx: mpsc::Sender<(u64, ViewerEvent)>,
    cancel: CancellationToken,
    session_valid_at: Option<tokio::time::Instant>,
    login_checked_at: Option<tokio::time::Instant>,
    // ! Probes of a refused session since the sign-in was asked: each one waits twice as long.
    login_probes: u32,
    profile_at: Option<tokio::time::Instant>,
    quiet_window: bool,
    bets: bets::Bets,
    chat: Option<Chat>,
    // ! By (channel, chatter): a mention cools down so a chatter spamming the
    // name once noticed does not spam the Journal or a notification back.
    mentioned_at: HashMap<(String, String), tokio::time::Instant>,
}

pub fn spawn(
    record: AccountRecord,
    credential: Credential,
    context: AccountContext,
) -> AccountHandle {
    let (commands, receiver) = mpsc::channel(16);
    let (settings, settings_changes) = watch::channel(record.settings.clone());
    let cancel = CancellationToken::new();
    let client = KickClient::new(
        context.http.clone(),
        credential.identity.user_id,
        credential.identity.username.clone(),
        credential.token.clone(),
        Some(record.id.clone()),
    );
    let (mut miner, snapshot) = AccountMiner::new(record, context, client.clone(), cancel.clone());
    miner.own_channel = credential.identity.own_channel();
    let id = miner.id.clone();
    let sheet = miner.sheet.subscribe();
    let task = tokio::spawn(async move { miner.run(receiver, settings_changes).await });

    AccountHandle {
        id,
        commands,
        settings,
        snapshot,
        sheet,
        cancel,
        task,
        client,
    }
}

impl<T: KickApi> AccountMiner<T> {
    fn new(
        record: AccountRecord,
        context: AccountContext,
        client: T,
        cancel: CancellationToken,
    ) -> (Self, watch::Receiver<AccountSnapshot>) {
        let initial = AccountSnapshot {
            id: record.id.clone(),
            login: record.login.clone(),
            own_channel: None,
            display_name: record.display_name.clone(),
            nickname: None,
            chosen_avatar: None,
            source: record.source,
            avatar_url: record.avatar_url.clone(),
            settings: record.settings.clone(),
            status: AccountStatus::Starting,
            problem: None,
            failing_read: None,
            state: AccountStatus::Starting.state(None),
            slots: vec![],
            capacity: scheduler::capacity(&record.settings, []),
            queue: vec![],
            left_out: vec![],
            streamers: vec![],
            strategy_results: vec![],
            progress: vec![],
            other_campaigns: vec![],
            refused_claims: vec![],
            drop_dates: HashMap::new(),
            gamification: GamificationView::default(),
            inventory_read_at: None,
            next_inventory_refresh_at: None,
            stats: context.stats.clone(),
            updated_at: Timestamp::now(),
            // ! Overwritten centrally by `Manager::snapshot`, never known this early.
            duplicate_elsewhere: false,
            farm_rows_set_aside: Vec::new(),
            pinned_rules: None,
            follow_sync: Default::default(),
        };
        let (snapshot, receiver) = watch::channel(initial);
        let mut betting = BettingDesk::new(&record.id);

        if let Err(error) = betting.read(&context.store, Timestamp::now()) {
            tracing::warn!(account = %record.login, %error, "the betting counts could not be read");
        }

        let mut milestones_reached: HashMap<String, Vec<ReachedMilestone>> = HashMap::new();

        match context.store.reached_milestones(&record.id) {
            Ok(rows) => {
                for (login, reached) in rows {
                    milestones_reached.entry(login).or_default().push(reached);
                }
            }
            Err(error) => {
                tracing::warn!(account = %record.login, %error, "the reached milestones could not be read")
            }
        }

        let drop_dates = context
            .store
            .claimed_drop_dates(&record.id)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %record.login, %error, "the claimed drops' dates could not be read");
                HashMap::new()
            });

        let (viewer_events_tx, viewer_events) = mpsc::channel(256);
        let stats = context.stats.clone();
        let kept = Kept {
            store: &context.store,
            login: &record.login,
        };
        let ready_drops: ReadyDrops =
            kept.read(&ready::store_key(&record.id), "the Drops told as ready");
        let gone_channels: BTreeSet<String> = kept.read(
            &gone::store_key(&record.id),
            "the channels Kick no longer knows",
        );
        let reward_hold: RewardHold = kept.read(
            &reward_hold::store_key(&record.id),
            "the Daily Reward's wait",
        );
        let channel_breaks: ChannelBreaks = kept.read(
            &channel_breaks::store_key(&record.id),
            "the channels left for a while",
        );
        let mut settings = record.settings;
        let excluded_on = settings.turn_off_excluded();
        let quiet_window = *context.quiet_window.borrow();
        let miner = Self {
            id: record.id,
            login: record.login,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            source: record.source,
            settings,
            excluded_on,
            sleeps_seen: context.sleeps.count(),
            context,
            client,
            status: AccountStatus::Starting,
            problem: None,
            reported: HashSet::new(),
            noticed: HashMap::new(),
            unlinked_told: HashSet::new(),
            ready_drops,
            missing_channels: HashMap::new(),
            gone_channels,
            watch_socket_problem: None,
            watch_socket_told: None,
            watched_seconds: 0,
            passes: 0,
            stats,
            campaigns: HashMap::new(),
            linked_state: HashMap::new(),
            progress: HashMap::new(),
            progress_at: None,
            progress_read_at: None,
            session_retry: ReadRetry::default(),
            progress_retry: ReadRetry::default(),
            drop_credit_at: Timestamp::now(),
            drop_progress_at: None,
            sleep_watch: miner_kit::clock::SleepWatch::default(),
            cooled_channels: HashMap::new(),
            unwatchable: HashMap::new(),
            channel_breaks,
            channels_cache: HashMap::new(),
            chatroom_ids: HashMap::new(),
            channel_ids: HashMap::new(),
            campaign_channels: HashMap::new(),
            drops_watch_read: None,
            refused_reads: HashMap::new(),
            category_reads: HashMap::new(),
            allowed_reads: HashMap::new(),
            idle_checked_at: None,
            channels_at: None,
            channels_retry: ReadRetry::default(),
            streamer_points: HashMap::new(),
            points_at: HashMap::new(),
            points_off: HashSet::new(),
            points_refusals: HashMap::new(),
            gamification: GamificationView::default(),
            gamification_at: None,
            streak_warned: None,
            reward_hold,
            followed: Vec::new(),
            followed_off_air: HashSet::new(),
            xp_follows_asked_at: None,
            xp_follows_tried: None,
            balances: KeptBalances::default(),
            followed_at: None,
            follows_retry: ReadRetry::default(),
            followed_live: Vec::new(),
            followed_live_at: None,
            milestones_reached,
            betting,
            held_bets: HashMap::new(),
            strategy_results: Vec::new(),
            claims: ClaimRegistry::default(),
            drop_dates,
            set_aside: HashMap::new(),
            last_queue: Vec::new(),
            last_left_out: Vec::new(),
            points_paused: Vec::new(),
            own_channel: String::new(),
            own_channel_told: false,
            snapshot,
            sheet: watch::Sender::new(AccountSheet::default()),
            slots: Vec::new(),
            viewer_events,
            viewer_events_tx,
            cancel,
            session_valid_at: None,
            login_checked_at: None,
            login_probes: 0,
            profile_at: None,
            quiet_window,
            bets: bets::Bets::default(),
            chat: None,
            mentioned_at: HashMap::new(),
        };

        miner.remember_settings_box_arts();

        (miner, receiver)
    }

    fn remember_settings_box_arts(&self) {
        let farm = &self.settings.farm.priority_categories;
        let excluded = self
            .settings
            .exclusions
            .categories
            .iter()
            .map(|e| &e.category);

        self.context.box_arts.remember(
            farm.iter()
                .chain(excluded)
                .filter_map(|entry| Some((entry.id.as_deref()?, entry.box_art_url.as_deref()))),
        );
    }

    fn emit(&mut self, kind: EventKind, title: impl Into<String>) -> MinerEvent {
        MinerEvent::new(&self.id, &self.login, kind, title)
    }

    fn illustrate(&self, event: &mut MinerEvent) {
        let context = &mut event.context;

        context.account_name = Some(self.display_name.clone());
        context.account_avatar = self.avatar_url.clone();

        let mut played = None;

        if let Some(login) = context.channel.clone() {
            let channel = self.channels_cache.get(&login).or_else(|| {
                self.slots
                    .iter()
                    .map(|s| &s.channel)
                    .find(|c| c.login == login)
            });

            if let Some(avatar) = channel.and_then(|c| c.avatar_url.clone()) {
                context.avatar = Some(avatar);
            }

            played = channel.and_then(|c| c.category.clone());
            context.channel_name = Some(channel.map(|c| c.display_name.clone()).unwrap_or(login));
        }

        if let Some(campaign) = context
            .campaign_id
            .as_deref()
            .and_then(|id| self.campaigns.get(id))
        {
            if let Some(art) = &campaign.category.box_art_url {
                context.art = Some(art.clone());
            }

            context.category = Some(campaign.category.name.clone());
            context.category_slug = Some(campaign.category.slug()).filter(|slug| !slug.is_empty());
            context.page = context
                .category_slug
                .as_ref()
                .map(|slug| format!("{}{slug}", crate::domain::GAME_PAGES));
            context.campaign_name = Some(campaign.name.clone());

            let drop = context
                .drop_id
                .as_deref()
                .and_then(|id| campaign.drops.iter().find(|d| d.id == id));

            if let Some(drop) = drop {
                context.drop_name = Some(drop.name.clone());

                if let Some(reward) = drop.benefits.first().and_then(|b| b.image_url.clone()) {
                    context.reward = Some(reward);
                }
            }
        }

        // ! An event about no campaign names the game its channel was playing.
        if context.category.is_none() {
            if let Some(category) = played {
                context.category_slug = Some(category.slug()).filter(|slug| !slug.is_empty());
                context.art = category.box_art_url;
                context.category = Some(category.name);
            }
        }
    }

    fn publish(&mut self, mut event: MinerEvent) {
        if event.context.channel.is_none() {
            if let Some(campaign_id) = event.context.campaign_id.as_deref() {
                event.context.channel = self
                    .slots
                    .iter()
                    .find(|slot| {
                        matches!(&slot.purpose, SlotPurpose::Drop { campaign_id: id, .. } if id == campaign_id)
                    })
                    .map(|slot| slot.channel.login.clone())
                    .or_else(|| self.campaign_channels.get(campaign_id).cloned());
            }
        }

        self.illustrate(&mut event);

        if event.context.miner.is_none() {
            event.context.miner = match event.context.campaign_id.as_deref() {
                Some(id) if self.campaigns.contains_key(id) => Some(MinerKind::Drops),
                _ if event.kind.generic() => None,
                _ => event
                    .context
                    .channel
                    .as_deref()
                    .and_then(|login| self.slots.iter().find(|s| s.channel.login == login))
                    .map(|slot| miner_of(&slot.purpose))
                    .or_else(|| event.kind.miner()),
            };
        }

        event.categorize();
        record_event(&self.context.store, &self.context.events, event);
    }

    fn set_status(&mut self, status: AccountStatus, problem: Option<ErrorCode>) {
        self.status = status;
        self.problem = problem;
    }

    async fn next_mention(chat: &mut Option<Chat>) -> ChatMention {
        match chat {
            Some(chat) => chat.next_mention().await,
            None => std::future::pending().await,
        }
    }

    async fn run(
        &mut self,
        mut commands: mpsc::Receiver<AccountCommand>,
        mut settings: watch::Receiver<AccountSettings>,
    ) {
        if !self.effectively_mining() {
            self.set_status(AccountStatus::Paused, None);
        }

        self.betting_settings_changed();
        self.push_snapshot();

        let mut pace = miner_kit::pace::Pace::new(TICK);

        let cancel = self.cancel.clone();

        loop {
            let next_bet = self.next_bet_at();

            let wake = tokio::select! { biased;
                _ = cancel.cancelled() => break,
                _ = sleep_until_some(next_bet) => Wake::Bets,
                Ok(()) = settings.changed() => Wake::Settings(Box::new(settings.borrow_and_update().clone())),
                Ok(()) = self.context.quiet_window.changed() => {
                    Wake::QuietWindow(*self.context.quiet_window.borrow_and_update())
                }
                command = commands.recv() => match command {
                    Some(command) => Wake::Command(command),
                    None => break,
                },
                Some((channel_id, event)) = self.viewer_events.recv() => Wake::ViewerEvent(channel_id, event),
                mention = Self::next_mention(&mut self.chat) => Wake::Mention(mention),
                _ = pace.tick() => Wake::Tick,
            };

            tokio::select! { biased;
                _ = cancel.cancelled() => break,
                _ = self.wake(wake) => {}
            }
        }

        self.resync_clock(Timestamp::now());
        self.stop_all_slots(StopReason::Stopped).await;
    }

    async fn wake(&mut self, wake: Wake) {
        // ! Before anything else: a pause asked right after a sleep would end the watch there.
        self.resync_clock(Timestamp::now());

        match wake {
            Wake::Bets => {
                self.place_due_bets().await;
                self.push_snapshot();
            }
            Wake::Settings(settings) => self.apply_settings(*settings).await,
            Wake::QuietWindow(active) => self.apply_quiet_window(active).await,
            Wake::Command(AccountCommand::Refresh) => {
                self.profile_at = None;
                self.progress_at = None;
                self.channels_at = None;
                self.tick().await;
            }
            Wake::Command(AccountCommand::CatalogChanged) => {
                self.progress_at = None;
                self.channels_at = None;
                self.tick().await;
            }
            Wake::Command(AccountCommand::RefreshInventory(reply)) => {
                let read = self.refresh_inventory_asked().await;

                self.push_snapshot();
                let _ = reply.send(read);
            }
            Wake::Command(AccountCommand::ClaimDrop(drop_id, reply)) => {
                let _ = reply.send(self.claim_drop_id(&drop_id).await);
            }
            Wake::Command(AccountCommand::ChangeChannel(channel_id, reply)) => {
                let changed = self.change_channel(&channel_id).await;

                self.push_snapshot();
                let _ = reply.send(changed);
            }
            Wake::Command(AccountCommand::ResumeBetting(login, reply)) => {
                let resumed = self.resume_betting(&login);

                self.push_snapshot();
                let _ = reply.send(resumed);
            }
            Wake::Command(AccountCommand::RestartVirtualStrategy { strategy_id, reply }) => {
                let restarted = self.restart_virtual_strategy(&strategy_id);

                self.push_snapshot();
                let _ = reply.send(restarted);
            }
            Wake::Command(AccountCommand::Session(reply)) => {
                if self.status == AccountStatus::LoginRequired {
                    let _ = reply.send(Err(Error::Unauthorized));

                    return;
                }

                let checked = self.ensure_session().await;

                if matches!(checked, Err(Error::Unauthorized)) {
                    self.require_login().await;
                    self.push_snapshot();
                }

                let _ = reply.send(checked);
            }
            Wake::ViewerEvent(channel_id, event) => {
                self.handle_viewer_event(channel_id, event).await;
            }
            Wake::Mention(mention) => self.on_mention(mention),
            Wake::Tick => self.tick().await,
        }
    }

    async fn apply_settings(&mut self, mut settings: AccountSettings) {
        let excluded_on = settings.turn_off_excluded();
        let followed_again = self
            .settings
            .exclusions
            .channels
            .iter()
            .any(|channel| !settings.exclusions.excludes_channel(&channel.id));
        let was_mining = self.effectively_mining();
        let channels_changed = watched_logins(&self.settings) != watched_logins(&settings)
            || self.settings.farms_campaigns() != settings.farms_campaigns()
            || self.settings.farms_points() != settings.farms_points()
            || self.settings.slots_mode != settings.slots_mode;
        // ! Drops turned on reads the inventory at once, not at the next pass.
        let reads_changed = self.settings.farms_campaigns() != settings.farms_campaigns();

        self.settings = settings;
        self.excluded_on = excluded_on;

        // ! A channel no longer excluded was not read with the followed ones.
        if followed_again {
            self.followed_live_at = None;
        }
        self.remember_settings_box_arts();
        self.forget_changed_milestones();
        self.betting_settings_changed();
        self.apply_mining_transition(was_mining).await;

        if channels_changed {
            self.channels_at = None;
        }

        if reads_changed {
            self.progress_at = None;
        }

        self.tick().await;
    }

    async fn apply_quiet_window(&mut self, active: bool) {
        if self.quiet_window == active {
            return;
        }

        let was_mining = self.effectively_mining();

        self.quiet_window = active;
        self.apply_mining_transition(was_mining).await;
        self.tick().await;
    }

    // ! Shared by a settings save and the quiet window edge: flips status
    // only on an actual mining-state change, and never while waiting for
    // sign-in. Doing so would hide the prompt behind "Paused" and, once the
    // window lifted, send the account through `require_login` again and
    // re-notify `SessionExpired` for a login it is still waiting on.
    async fn apply_mining_transition(&mut self, was_mining: bool) {
        if self.effectively_mining() == was_mining || self.status == AccountStatus::LoginRequired {
            return;
        }

        if self.effectively_mining() {
            self.set_status(AccountStatus::Starting, None);
        } else {
            self.stop_all_slots(StopReason::Paused).await;
            self.set_status(AccountStatus::Paused, None);
        }
    }

    // ! `enabled` is the manual switch; a scheduled pause or the global quiet
    // window stop mining too, independently of it.
    fn effectively_mining(&self) -> bool {
        self.settings.enabled
            && !self.quiet_window
            && !self
                .settings
                .paused_until
                .is_some_and(|until| Timestamp::now() < until)
    }

    // ! A pass that comes long after the previous one means the account did
    // not run in between (the machine slept, or the loop was held up): the
    // stall clock restarts fresh instead of counting that gap as a stall.
    fn resync_clock(&mut self, wall: Timestamp) {
        self.context.sleeps.look();

        for sleep in self.context.sleeps.after(self.sleeps_seen) {
            self.sleeps_seen += 1;
            self.split_watches(sleep);
        }

        let Some(gap) = self.sleep_watch.woke(wall) else {
            return;
        };

        tracing::info!(
            account = %self.login,
            gap_secs = gap.as_secs(),
            "woke from sleep: resetting the Drops stall clock",
        );

        self.drop_credit_at = wall;
    }

    // ! The time asleep is not time watched: each watch ends where it began, and starts again.
    fn split_watches(&mut self, sleep: Sleep) {
        let watched: Vec<(Channel, SlotPurpose)> = self
            .slots
            .iter()
            .filter(|slot| slot.since < sleep.from)
            .map(|slot| (slot.channel.clone(), slot.purpose.clone()))
            .collect();

        for (channel, purpose) in watched {
            let mut stopped = self
                .emit(
                    EventKind::WatchStopped,
                    format!("Stopped watching {} (asleep)", channel.display_name),
                )
                .context(EventContext {
                    miner: Some(miner_of(&purpose)),
                    ..EventContext::channel(&channel.login)
                });
            stopped.at = sleep.from;
            self.publish(stopped);

            let mut started = self.watch_started_event(&channel, &purpose);
            started.at = sleep.to;
            self.publish(started);
        }
    }

    // ! Kick's own clock, from the answers' `Date` header: the device has one
    // clock, so its drift is told by whichever account sees it first, once
    // per episode.
    fn report_clock_skew(&mut self) {
        if let Some(offset) = self.context.clock.skew_to_tell() {
            let minutes = u32::try_from(offset.abs().as_mins()).unwrap_or(u32::MAX);
            let event = self
                .emit(
                    EventKind::Error,
                    format!(
                        "This device's clock is about {minutes} minutes off: Drops progress, live status and claims can be wrong until it is fixed",
                    ),
                )
                .context(EventContext {
                    notice: Some(Notice::ClockSkew),
                    required: Some(minutes),
                    ..EventContext::default()
                });

            self.publish(event);
        }
    }

    async fn tick(&mut self) {
        self.passes = self.passes.wrapping_add(1);
        self.report_clock_skew();
        self.close_forgotten_bets(Timestamp::now());

        if self.status != AccountStatus::LoginRequired {
            self.problem = None;
        }

        if !self.effectively_mining() {
            self.forget_failures();
            self.push_snapshot();

            return;
        }

        if self.status == AccountStatus::LoginRequired && !self.session_back().await {
            self.push_snapshot();

            return;
        }

        if let Err(error) = self.ensure_session().await {
            match error {
                Error::Unauthorized => self.require_login().await,
                other => {
                    self.session_retry.failed(
                        tokio::time::Instant::now(),
                        TICK,
                        Some(other.code()),
                    );
                    self.report_problem(other);
                }
            }

            self.push_snapshot();

            return;
        }

        let now = tokio::time::Instant::now();
        let lasted = self.session_retry.succeeded(now);

        self.tell_answered_again(AccountRead::Session, lasted);

        if self
            .progress_at
            .is_none_or(|at| now.duration_since(at) >= self.progress_interval())
            && self.progress_retry.due(now)
        {
            // ! An account not farming Drops never reads its inventory: nothing it holds is
            // claimed automatically with Drops off. Its campaign list still comes from the
            // catalogue: the idle watch and the points pause keep their streams out by it.
            if !self.settings.farms_campaigns() {
                self.rebuild_campaigns().await;
                self.progress_retry.forget();
                self.progress_at = Some(now);
                self.forget_stale_state();
            } else if let Err(error) = self.read_progress(now).await {
                self.handle_error(error).await;
            }
        }

        if self
            .channels_at
            .is_none_or(|at| now.duration_since(at) >= CHANNELS_INTERVAL)
            && self.channels_retry.due(now)
        {
            if let Err(error) = self.refresh_channels().await {
                self.channels_retry
                    .failed(now, CHANNELS_INTERVAL, retried(&error));
                self.handle_error(error).await;
            } else {
                self.channels_at = Some(now);

                let lasted = self.channels_retry.succeeded(now);

                self.tell_answered_again(AccountRead::Channels, lasted);
            }
        }

        for code in [
            self.progress_retry.problem(),
            self.channels_retry.problem(),
            self.follows_retry.problem(),
        ]
        .into_iter()
        .flatten()
        {
            self.set_problem(code);
        }

        // ! A sign-in asked by any step ends the pass there: the steps after
        // it would watch again and reopen the sockets `require_login` closed.
        if self.stopped_for_sign_in() {
            return;
        }

        self.refresh_gamification(now, self.context.clock.corrected_now())
            .await;

        if self.stopped_for_sign_in() {
            return;
        }

        self.refresh_follows(now).await;

        if self.stopped_for_sign_in() {
            return;
        }

        // ! The first plan already ranks the channels by them.
        if self.settings.channel_points.balance_priority {
            self.refresh_points(now).await;

            if self.stopped_for_sign_in() {
                return;
            }
        }

        self.apply_plan(Timestamp::now()).await;

        if self.stopped_for_sign_in() {
            return;
        }

        self.claim_available_drops().await;

        if self.stopped_for_sign_in() {
            return;
        }

        self.refresh_points(now).await;

        if self.stopped_for_sign_in() {
            return;
        }

        self.refresh_predictions(now).await;

        if self.stopped_for_sign_in() {
            return;
        }

        self.sync_chat();

        if self.slots.is_empty() {
            self.watch_socket_problem = None;
            self.watch_socket_told = None;
        }

        if let Some(code) = self.watch_socket_problem {
            self.problem = Some(self.named(code));
        }

        let status = if self.slots.is_empty() {
            AccountStatus::Idle
        } else {
            AccountStatus::Mining
        };

        if self.problem.is_none() {
            self.reported.clear();
            self.noticed.clear();
        }

        self.set_status(status, self.problem);
        self.push_snapshot();
    }

    fn stopped_for_sign_in(&mut self) -> bool {
        let stopped = self.status == AccountStatus::LoginRequired;

        if stopped {
            self.push_snapshot();
        }

        stopped
    }

    fn progress_interval(&self) -> Duration {
        if self.has_drop_slot() {
            PROGRESS_ACTIVE_INTERVAL
        } else {
            PROGRESS_IDLE_INTERVAL
        }
    }

    async fn read_progress(&mut self, now: tokio::time::Instant) -> Result<()> {
        let read = self.refresh_progress().await;
        let interval = self.progress_interval();

        match &read {
            Ok(()) => {
                self.progress_at = Some(now);
                self.progress_read_at = Some(Timestamp::now());
                let lasted = self.progress_retry.succeeded(now);

                self.tell_answered_again(AccountRead::Inventory, lasted);
                self.forget_stale_state();
            }
            Err(error) => {
                self.progress_retry.failed(now, interval, retried(error));
                self.ask_sign_in_host(error).await;
            }
        }

        read
    }

    async fn refresh_inventory_asked(&mut self) -> Result<()> {
        if self
            .next_inventory_refresh_at()
            .is_some_and(|next| Timestamp::now() < next)
        {
            return Err(Error::ActionRateLimited);
        }

        if self.status == AccountStatus::LoginRequired {
            return Err(Error::Unauthorized);
        }

        if let Err(error) = self.ensure_session().await {
            if error == Error::Unauthorized {
                self.require_login().await;
            }

            return Err(error);
        }

        let read = self.read_progress(tokio::time::Instant::now()).await;

        if let Err(error) = &read {
            self.handle_error(error.clone()).await;
        }

        read
    }

    fn next_inventory_refresh_at(&self) -> Option<Timestamp> {
        self.progress_read_at
            .and_then(|at| at.checked_add(INVENTORY_MANUAL_GAP).ok())
    }

    // ! Session-long bookkeeping keeps only what the account still knows: campaigns still read.
    fn forget_stale_state(&mut self) {
        self.claims.forget_stale(&self.campaigns);
        self.campaign_channels
            .retain(|campaign_id, _| self.campaigns.contains_key(campaign_id));
        self.allowed_reads
            .retain(|campaign_id, _| self.campaigns.contains_key(campaign_id));
    }

    async fn handle_error(&mut self, error: Error) {
        match error {
            Error::Unauthorized => self.session_refused().await,
            other => self.report_problem(other),
        }
    }

    // ! A Kick hiccup (WAF, 5xx) that the next poll clears is no news to the
    // operator, only one that comes back is.
    fn report_problem(&mut self, error: Error) {
        let transient = crate::kick::http::transient(&error);

        self.report(error, transient);
    }

    fn report(&mut self, error: Error, transient: bool) {
        let code = error.code();

        match self.verdict(code, transient) {
            tracing::Level::WARN => tracing::warn!(account = %self.login, "{error}"),
            tracing::Level::INFO => tracing::info!(account = %self.login, "{error}"),
            _ => tracing::debug!(account = %self.login, "{error}"),
        }

        self.set_problem(code);
    }

    fn verdict(&mut self, code: ErrorCode, transient: bool) -> tracing::Level {
        match self.noticed.get(&code).copied() {
            Some(pass) if transient && pass == self.passes => tracing::Level::DEBUG,
            Some(_) => {
                self.noticed.remove(&code);

                tracing::Level::WARN
            }
            None if self.reported.contains(&code) => tracing::Level::DEBUG,
            None if transient => {
                self.noticed.insert(code, self.passes);

                tracing::Level::INFO
            }
            None => tracing::Level::WARN,
        }
    }

    fn set_problem(&mut self, code: ErrorCode) {
        self.reported.insert(code);
        self.problem = Some(self.named(code));
    }

    // ! An address blocked on the way says so, not that the whole platform is out of reach.
    fn named(&self, code: ErrorCode) -> ErrorCode {
        match code {
            ErrorCode::NetworkError if self.client.data_blocked() => ErrorCode::DataBlocked,
            code => code,
        }
    }

    fn forget_failures(&mut self) {
        for retry in [
            &mut self.session_retry,
            &mut self.progress_retry,
            &mut self.channels_retry,
        ] {
            retry.forget();
        }
    }

    fn tell_answered_again(&self, read: AccountRead, lasted: Option<Duration>) {
        if let Some(lasted) = lasted {
            let minutes = lasted.as_secs() / 60;

            tracing::info!(account = %self.login, ?read, minutes, "answered again");
        }
    }

    fn has_drop_slot(&self) -> bool {
        self.slots
            .iter()
            .any(|slot| matches!(slot.purpose, SlotPurpose::Drop { .. }))
    }
}

// ! A refused session is the sign-in's own business, decided by its probe.
fn retried(error: &Error) -> Option<ErrorCode> {
    (*error != Error::Unauthorized).then(|| error.code())
}

fn watched_logins(settings: &AccountSettings) -> std::collections::BTreeSet<&str> {
    settings
        .channel_points
        .streamers
        .iter()
        .filter(|streamer| streamer.enabled)
        .map(|streamer| streamer.login.as_str())
        .collect()
}

fn miner_of(purpose: &SlotPurpose) -> MinerKind {
    match purpose {
        SlotPurpose::Drop { .. } => MinerKind::Drops,
        SlotPurpose::Points { .. } => MinerKind::Points,
        SlotPurpose::Idle { .. } => MinerKind::Level,
    }
}
