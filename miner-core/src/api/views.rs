use std::collections::HashMap;

use jiff::Timestamp;
use miner_kit::account::status::AccountState;
use miner_kit::chosen_avatar::ChosenAvatar;
use miner_kit::follow_sync::FollowSyncView;
use miner_kit::keep_awake::Farming;
use miner_kit::predictions;
use miner_kit::read_retry::FailingRead;
use miner_kit::updates::AvailableUpdate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{
    AccountSettings, AccountSettingsPatch, FarmRowKind, GlobalSettings, StreamerSettings,
};
use crate::domain::{Campaign, Channel, PointsState, StreakDay};
use crate::error::ErrorCode;
use crate::events::{MinerEvent, MinerKind};
use crate::scheduler::{ExcludedBy, LeftOutCampaign, PointsPause, QueueItem, SlotPurpose};
use crate::store::{AccountSource, VaultStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum AccountStatus {
    #[default]
    Starting,
    Mining,
    Idle,
    Paused,
    LoginRequired,
}

impl AccountStatus {
    // ! What keeps the computer awake: an account waiting for a sign-in farms nothing.
    pub fn farming(self) -> Farming {
        match self {
            Self::Mining => Farming::Active,
            Self::Starting | Self::Idle => Farming::Waiting,
            Self::Paused | Self::LoginRequired => Farming::Stopped,
        }
    }

    // ! An error stops the account until the user acts, even paused; any other problem is a
    // warning.
    pub fn state(self, problem: Option<ErrorCode>) -> AccountState {
        match (self, problem) {
            (Self::LoginRequired, _) => AccountState::Error,
            (_, Some(code)) if code.stops_account() => AccountState::Error,
            (_, Some(_)) => AccountState::Warning,
            (Self::Starting, None) => AccountState::Starting,
            (Self::Mining, None) => AccountState::Running,
            (Self::Idle, None) => AccountState::Idle,
            (Self::Paused, None) => AccountState::Paused,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "DropProgressViewType")]
pub struct DropProgressView {
    pub campaign_id: String,
    pub campaign_name: String,
    pub category: String,
    pub drop_id: String,
    pub drop_name: String,
    pub current_minutes: u32,
    pub required_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "SlotViewType")]
pub struct SlotView {
    pub channel: Channel,
    pub purpose: SlotPurpose,
    pub miner: MinerKind,
    pub since: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drop: Option<DropProgressView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub points: Option<PointsState>,
    // ! Another live channel would take over were this one left (`CHANGE_CHANNEL`).
    #[serde(default)]
    pub replaceable: bool,
    // ! Kick's numeric channel id, the one the kick-alerts.com stats and
    // live status key on; `channel.id` holds the slug.
    #[serde(skip)]
    #[ts(skip)]
    pub channel_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "StreamerViewType")]
pub struct StreamerView {
    pub login: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub channel: Option<Channel>,
    pub points: PointsState,
    #[serde(default)]
    pub watching: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused: Option<PointsPause>,
    // ! The exclusion behind an `EXCLUDED` pause: its list, on the channel points side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused_by: Option<ExcludedBy>,
    // ! A channel points goal of the user's is under way there: the viewing order's `GOAL` rule takes
    // it while it is live.
    #[serde(default)]
    pub goal_pending: bool,
    // ! The streamer's milestones already reached, kept until changed or removed.
    #[serde(default)]
    pub milestones_reached: Vec<ReachedMilestone>,
    // ! While a loss limit is set there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bet_loss: Option<miner_kit::predictions::BetLoss>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ReachedMilestoneType")]
pub struct ReachedMilestone {
    pub kind: crate::config::MilestoneKind,
    pub value: u32,
    pub reached_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "AccountStatsType")]
pub struct AccountStats {
    pub drops_claimed: u64,
    pub points_earned: i64,
    pub minutes_watched: u64,
    pub predictions_won: u64,
    pub predictions_lost: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "AccountSnapshotType")]
pub struct AccountSnapshot {
    pub id: String,
    pub login: String,
    // ! Its own channel's slug as its session gives it, once its task read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub own_channel: Option<String>,
    pub display_name: String,
    // ! The user's own name for the account, shown for `display_name` inside the app. Set centrally
    // in `Manager::snapshot`, never by the account's own task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nickname: Option<String>,
    // ! The picture the user drew for the account, shown for `avatar_url` inside the app, set as the
    // nickname is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chosen_avatar: Option<ChosenAvatar>,
    pub source: AccountSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub settings: AccountSettings,
    pub status: AccountStatus,
    // ! A problem worth showing: one that asks for the user or stops something at once, or a read
    // that has kept failing (`failing_read`). A passing failure is only in the logs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failing_read: Option<FailingRead>,
    // ! `status` and `problem` read as the app and the site show them (`AccountStatus::state`).
    pub state: AccountState,
    pub slots: Vec<SlotView>,
    // ! How many channels the account may watch right now, `slots` included.
    pub capacity: u32,
    pub queue: Vec<QueueItem>,
    // ! From the same plan as `queue`: every running campaign out of it, with why.
    #[serde(default)]
    pub left_out: Vec<LeftOutCampaign>,
    pub streamers: Vec<StreamerView>,
    // ! What each strategy of the account has done, with real points and with virtual ones; one that
    // has never bet has none.
    #[serde(default)]
    #[ts(as = "Vec<miner_kit::predictions::StrategyResult>")]
    pub strategy_results: Vec<miner_kit::predictions::StrategyResult>,
    // ! A catalogue campaign comes as this account's state only: the interface adds the catalogue.
    pub progress: Vec<CampaignProgress>,
    pub other_campaigns: Vec<Campaign>,
    // ! The drops whose claim Kick refused (not a link gap: see `Campaign::connect_url`/`linked`), until their link state changes.
    #[serde(default)]
    pub refused_claims: Vec<String>,
    // ! By drop id: when the journal last saw the miner claim it (Kick gives no claim date).
    #[serde(default)]
    pub drop_dates: HashMap<String, Timestamp>,
    pub gamification: GamificationView,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub inventory_read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_inventory_refresh_at: Option<Timestamp>,
    pub stats: AccountStats,
    pub updated_at: Timestamp,
    // ! The site's own live-status answer: another installation also reports this platform
    // account online (`miner_kit::account::status::ElsewhereNotice`, never named). Set centrally
    // in `Manager::snapshot`, from `SiteAccount::elsewhere`, never by the account's own task.
    #[serde(default)]
    pub duplicate_elsewhere: bool,
    // ! The rows « Only my pinned campaigns » switched off and gives back once it is left. Set
    // centrally in `Manager::snapshot`.
    #[serde(default)]
    pub farm_rows_set_aside: Vec<FarmRowKind>,
    // ! What this account farms otherwise since the update, told once (`NoticeKey::PinnedRules`).
    // Set centrally in `Manager::snapshot`, as `duplicate_elsewhere`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pinned_rules: Option<PinnedRulesView>,
    // ! What « Add the channels I follow » did, set centrally in `Manager::snapshot`.
    #[serde(default)]
    pub follow_sync: FollowSyncView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "PinnedRulesType")]
pub struct PinnedRulesView {
    // ! « Only my pinned campaigns » now holds for the reward rows and the campaigns placed by hand.
    pub narrowed: bool,
    // ! The campaigns pinned before the update that are farmed though their row is off.
    pub farmed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CampaignProgressType")]
pub struct CampaignProgress {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub linked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub connect_url: Option<String>,
    pub in_inventory: bool,
    // ! Only the rewards whose state differs from the catalogue's.
    pub drops: Vec<DropState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "DropStateType")]
pub struct DropState {
    pub id: String,
    pub current_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instance_id: Option<String>,
    pub claimed: bool,
    pub claimable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preconditions_met: Option<bool>,
}

// ! One challenge of `gamification/challenges`: the Daily Reward and each
// running event case track here, auto-claim-eligible per `Challenge::eligible`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ChallengeViewType")]
pub struct ChallengeView {
    pub id: String,
    pub name: String,
    pub is_daily: bool,
    pub progress: u64,
    pub threshold: u64,
    // ! `progress` and `threshold` are watched minutes; otherwise a bare count.
    pub in_minutes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ends_at: Option<Timestamp>,
    pub claimable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub claimed_at: Option<Timestamp>,
    // ! From its last won case, Kick's own claim payload carries no name:
    // recovered from its asset filename (see `kick::gamification::claim_challenge`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_reward_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_reward_rarity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_reward_image_url: Option<String>,
}

// ! The account's day streak as Kick has it. Kick's day ends at midnight UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "StreakViewType")]
pub struct StreakView {
    pub days: u32,
    pub week: Vec<StreakDay>,
    pub recharges: u32,
    // ! The missed days recharges can still give back, one each: spending them is the user's own, on
    // Kick.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub missed_days: Option<u32>,
    pub today_done: bool,
    // ! What is left to watch for today's Daily Reward, 0 once it only has to be claimed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub minutes_left: Option<u32>,
    // ! The Daily Reward is ready but waits until then: claimed first, it would end a streak a recharge
    // can still save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reward_held_until: Option<Timestamp>,
    // ! From then on, a day not counted yet is a warning.
    pub warn_at: Timestamp,
    pub day_ends_at: Timestamp,
}

// ! Account-wide level/XP and the daily challenges, polled every 5 min:
// absent fields mean the first read has not landed yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "GamificationViewType")]
pub struct GamificationView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub progress_xp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub xp_to_next_level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub total_xp: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub badge_image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub streak_days: Option<u32>,
    // ! Absent without a streak: none begun, or lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub streak: Option<StreakView>,
    #[serde(default)]
    pub challenges: Vec<ChallengeView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "CatalogViewType")]
pub struct CatalogView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fetched_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub problem: Option<ErrorCode>,
    // ! How often the catalogue is read now: the miner's own pace, or longer
    // when the API's allowance for this caller (anonymous, signed out) is.
    pub interval_seconds: u64,
    // ! The miner's own pace, what signing in to the site gives.
    pub cadence_seconds: u64,
}

// ! Only present for `InstallKind::Server`, built from the one shared prefix constant
// and the running server's own processor (see `binary_asset_arch`): the exact file to install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "BinaryAssetType")]
pub struct BinaryAsset {
    pub prefix: String,
    pub arch: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(rename = "SnapshotType")]
pub struct Snapshot {
    pub version: String,
    pub install_kind: super::InstallKind,
    // ! A server whose dashboard has a public address: the notification webhook reaches the
    // local network only when the user allows it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub public_dashboard: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub binary_asset: Option<BinaryAsset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub home_assistant_slug: Option<String>,
    // ! The dashboard's interface build: a tab that loaded another one reloads, even when the version is the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub build: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub update_available: Option<AvailableUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub update_checked_at: Option<Timestamp>,
    // ! Due 48 h after the first start, until the window is closed once.
    pub star_prompt: bool,
    // ! The version run before an update, until its « What's new » window is seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub whats_new_since: Option<String>,
    // ! The welcome window (kick-alerts.com sign-in first) was closed once on this installation.
    pub welcome_done: bool,
    pub accounts: Vec<AccountSnapshot>,
    pub catalog: CatalogView,
    pub settings: GlobalSettings,
    // ! Derived from `settings.history_retention`, so the UI never computes
    // its own day count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub history_retention_days: Option<u32>,
    // ! Computed server-side from `settings.quiet_window` and `settings.time_zone`,
    // so a clock that drifted in the browser never disagrees with it.
    #[serde(default)]
    pub quiet_window_active: bool,
    pub vault: VaultStatus,
    pub recent_events: Vec<MinerEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub import: Option<ImportTokensFlowView>,
    // ! The core's own limits, so the UI shows and checks them without a copy.
    pub limits: CoreLimits,
    // ! Built from `AccountSettings::default()`, see
    // `AccountSettingsPatch::defaults()`.
    pub import_default_patch: AccountSettingsPatch,
    // ! What a channel the user adds starts with, built from
    // `StreamerSettings::default()` so the UI keeps no copy of it.
    pub new_streamer: StreamerSettings,
    // ! A strategy as it is made, before its settings are chosen: virtual, without a name or an id.
    pub new_strategy: miner_kit::predictions::strategies::BetStrategy,
    pub kick_login: KickMarker,
    pub site_account: AccountView,
    // ! The product site every link of the dashboard is built from
    // (`account::site_address`): the real one, or a test site on this machine.
    pub site_url: String,
}

impl Snapshot {
    // ! The busiest account's.
    pub fn farming(&self) -> Farming {
        self.accounts
            .iter()
            .map(|account| account.status.farming())
            .max()
            .unwrap_or_default()
    }

    // ! The proxies' and notification targets' credentials, and a pending
    // kick-alerts.com sign-in code (whoever enters it first links the miner
    // to their own account), stay with the readers allowed to change the
    // settings (`settings:write`): a narrower local API token gets them blank.
    pub fn hide_secrets(&mut self) {
        self.settings.hide_secrets();
        self.site_account.sign_in = None;

        for account in &mut self.accounts {
            account.settings.proxy.clear();
        }
    }

    // ! The journal entries the snapshot carries: `logs:read` only, like the
    // journal itself.
    pub fn hide_journal(&mut self) {
        self.recent_events.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CoreLimitsType")]
pub struct CoreLimits {
    pub token_import_max: u32,
    pub token_line_max_chars: u32,
    // ! What the exported file says it is, with the sign-ins (`accounts_file_version`) or without.
    pub accounts_file_kind: std::borrow::Cow<'static, str>,
    pub accounts_file_version: u32,
    pub accounts_file_max_bytes: u32,
    pub accounts_file_password_min_chars: u32,
    pub channels_lookup_max: u32,
    pub search_min_chars: u32,
    pub passphrase_min_chars: u32,
    pub requests_bucket_minutes: u32,
    pub max_watched_channels: u32,
    pub channel_break_minutes: u32,
    // ! The most lines a bug report holds, per source: the logs, the requests.
    pub report_lines_max: u32,
    #[ts(as = "Vec<crate::config::ProxyScheme>")]
    pub proxy_schemes: [crate::config::ProxyScheme; 6],
    #[ts(as = "Vec<u16>")]
    pub interface_scales: [u16; miner_kit::interface_scale::INTERFACE_SCALES.len()],
    pub interface_scale_default: u16,
    pub notify_template_max_chars: u32,
    pub ntfy_topic_max_chars: u32,
    pub drop_milestones_max: u32,
    pub drop_ready_reminder_hours: u32,
    pub notify_preview_samples_max: u32,
    pub bet_percentage_min_tenths: u32,
    pub bet_percentage_max: u32,
    pub bet_points_min: u32,
    pub bet_points_max: u32,
    pub bet_delay_seconds_min: u32,
    pub bet_delay_seconds_max: u32,
    pub bet_timing_percent_min: u32,
    pub bet_timing_percent_max: u32,
    pub bet_gap_percent_min: u32,
    pub bet_gap_percent_max: u32,
    pub bet_min_bettors_min: u32,
    pub bet_min_bettors_max: u32,
    pub bet_min_odds_min_hundredths: u32,
    pub bet_min_odds_max: u32,
    pub bet_loss_limit_min: u32,
    pub bet_loss_limit_default: u32,
    pub bet_min_odds_default_hundredths: u32,
    pub bet_elapsed_seconds_max: u32,
    pub bet_title_max_length: u32,
    pub bet_titles_max: u32,
    pub bet_rules_max: u32,
    pub bet_rule_chance_min: u32,
    pub bet_rule_chance_max: u32,
    pub bet_stake_min: u32,
    pub virtual_strategies_max: u32,
    pub strategy_name_max_length: u32,
    pub virtual_balance_min: u32,
    pub virtual_balance_max: u32,
    pub virtual_balance_default: u32,
    pub nickname_max_length: u32,
    pub milestones_max: u32,
    pub milestone_points_max: u32,
    pub snapshot_push_ms: u32,
}

impl CoreLimits {
    pub const CURRENT: Self = Self {
        token_import_max: crate::api::TOKENS_IMPORT_MAX as u32,
        token_line_max_chars: crate::api::TOKEN_LINE_MAX_CHARS as u32,
        accounts_file_kind: std::borrow::Cow::Borrowed(crate::miner::manager::ACCOUNTS_FILE_KIND),
        accounts_file_version: miner_kit::accounts_file::VERSION,
        accounts_file_max_bytes: miner_kit::accounts_file::MAX_BYTES as u32,
        accounts_file_password_min_chars: miner_kit::accounts_file::PASSWORD_MIN_CHARS as u32,
        channels_lookup_max: crate::api::CHANNELS_LOOKUP_MAX as u32,
        search_min_chars: crate::miner::manager::SEARCH_MIN_CHARS as u32,
        passphrase_min_chars: crate::miner::manager::PASSPHRASE_MIN_CHARS as u32,
        requests_bucket_minutes: crate::requests::BUCKET_MINUTES as u32,
        max_watched_channels: crate::config::MAX_WATCHED_CHANNELS as u32,
        channel_break_minutes: miner_kit::channel_breaks::CHANNEL_BREAK_MINUTES,
        report_lines_max: miner_kit::requests::REPORT_MAX as u32,
        proxy_schemes: crate::config::ProxyScheme::ALL,
        interface_scales: miner_kit::interface_scale::INTERFACE_SCALES,
        interface_scale_default: miner_kit::interface_scale::DEFAULT_INTERFACE_SCALE,
        ntfy_topic_max_chars: miner_kit::notifications::NTFY_TOPIC_MAX_CHARS as u32,
        notify_template_max_chars: miner_kit::notifications::format::TEMPLATE_MAX_CHARS as u32,
        drop_milestones_max: miner_kit::notifications::format::MILESTONES_MAX as u32,
        drop_ready_reminder_hours: miner_kit::ready_drops::REMINDER_HOURS,
        notify_preview_samples_max: miner_kit::notifications::PREVIEW_SAMPLES_MAX as u32,
        snapshot_push_ms: crate::api::SNAPSHOT_PUSH_DEBOUNCE_MS as u32,
        bet_percentage_min_tenths: (*predictions::BET_PERCENTAGE.start() * 10.0).round() as u32,
        bet_percentage_max: *predictions::BET_PERCENTAGE.end() as u32,
        bet_points_min: predictions::BET_POINTS_MIN,
        bet_points_max: predictions::MAX_PREDICTION_POINTS as u32,
        bet_delay_seconds_min: *predictions::BET_DELAY_SECONDS.start(),
        bet_delay_seconds_max: *predictions::BET_DELAY_SECONDS.end(),
        bet_timing_percent_min: *predictions::BET_TIMING_PERCENT.start() as u32,
        bet_timing_percent_max: *predictions::BET_TIMING_PERCENT.end() as u32,
        bet_gap_percent_min: *predictions::BET_GAP_PERCENT.start() as u32,
        bet_gap_percent_max: *predictions::BET_GAP_PERCENT.end() as u32,
        bet_min_bettors_min: *predictions::BET_MIN_BETTORS.start(),
        bet_min_bettors_max: *predictions::BET_MIN_BETTORS.end(),
        bet_min_odds_min_hundredths: (*miner_kit::predictions::BET_MIN_ODDS.start() * 100.0 + 0.5)
            as u32,
        bet_min_odds_max: *miner_kit::predictions::BET_MIN_ODDS.end() as u32,
        bet_loss_limit_min: miner_kit::predictions::BET_LOSS_LIMIT_MIN,
        bet_loss_limit_default: miner_kit::predictions::BET_LOSS_LIMIT_DEFAULT,
        bet_min_odds_default_hundredths: (miner_kit::predictions::BET_MIN_ODDS_DEFAULT * 100.0
            + 0.5) as u32,
        bet_elapsed_seconds_max: miner_kit::predictions::BET_ELAPSED_SECONDS_MAX,
        bet_title_max_length: miner_kit::predictions::BET_TITLE_MAX_LENGTH as u32,
        bet_titles_max: miner_kit::predictions::BET_TITLES_MAX as u32,
        bet_rules_max: miner_kit::predictions::BET_RULES_MAX as u32,
        bet_rule_chance_min: *miner_kit::predictions::BET_RULE_CHANCE.start() as u32,
        bet_rule_chance_max: *miner_kit::predictions::BET_RULE_CHANCE.end() as u32,
        bet_stake_min: miner_kit::predictions::MIN_PREDICTION_POINTS as u32,
        virtual_strategies_max: miner_kit::predictions::VIRTUAL_STRATEGIES_MAX as u32,
        strategy_name_max_length: miner_kit::predictions::STRATEGY_NAME_MAX_LENGTH as u32,
        virtual_balance_min: miner_kit::predictions::VIRTUAL_BALANCE_MIN,
        virtual_balance_max: miner_kit::predictions::VIRTUAL_BALANCE_MAX,
        virtual_balance_default: miner_kit::predictions::VIRTUAL_BALANCE_DEFAULT,
        nickname_max_length: miner_kit::nickname::NICKNAME_MAX_LENGTH as u32,
        milestones_max: crate::config::MILESTONES_MAX as u32,
        milestone_points_max: *crate::config::MILESTONE_POINTS.end(),
    };
}

// ! Always empty: the installed Home Assistant integrations tell the two miners apart by this key of
// the snapshot, and refuse one without it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "KickMarkerType")]
pub struct KickMarker {}

pub use miner_kit::account::link::{AccountConnection, AccountProfile, AccountSignInStatus};

pub type AccountSignIn = miner_kit::account::link::AccountSignIn<ErrorCode>;
pub type AccountView = miner_kit::account::link::AccountView<ErrorCode>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TokenCheckType")]
pub struct TokenCheck {
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub already_added: bool,
}

// ! Followed through the snapshot like a sign-in:
// the commit step runs as a cancellable background job, not a single
// blocking request, so a long list or a lock mid-import never leaves the
// UI with no way to know where it stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ImportTokensFlowViewType")]
pub struct ImportTokensFlowView {
    pub flow_id: String,
    pub lines: Vec<ImportTokenOutcome>,
    pub status: ImportTokensFlowStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ImportTokensFlowStatus {
    Running,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ImportTokenOutcomeType")]
pub enum ImportTokenOutcome {
    Pending,
    Checking,
    Imported {
        account_id: String,
        #[serde(default)]
        refreshed: bool,
    },
    // ! Added from an accounts file whose sign-in had ended: everything but that is there.
    SignInAgain {
        account_id: String,
    },
    Failed {
        problem: ErrorCode,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ImportTokenOutcomeKind {
    Pending,
    Checking,
    Imported,
    SignInAgain,
    Failed,
}

impl ImportTokenOutcome {
    pub fn kind(&self) -> ImportTokenOutcomeKind {
        match self {
            Self::Pending => ImportTokenOutcomeKind::Pending,
            Self::Checking => ImportTokenOutcomeKind::Checking,
            Self::Imported { .. } => ImportTokenOutcomeKind::Imported,
            Self::SignInAgain { .. } => ImportTokenOutcomeKind::SignInAgain,
            Self::Failed { .. } => ImportTokenOutcomeKind::Failed,
        }
    }
}
