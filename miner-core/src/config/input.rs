use super::*;

use std::collections::BTreeMap;

use crate::scheduler::SlotPurposeKind;
use miner_kit::follow_sync::FollowSyncInterval;
use miner_kit::notifications::{MilestoneStep, NotificationMode};
use miner_kit::predictions::titles::list_or_text;
use serde::{Deserialize, Deserializer};

pub use miner_kit::notifications::{
    DiscordSettings, NtfySettings, TelegramSettings, WebhookSettings,
};

// ! The stored settings stay lenient (`serde(default)`): a build reads what
// another one wrote. The API takes the exact shape, so a misspelt or missing key
// is refused instead of silently resetting a setting.
macro_rules! strict_input {
    ($input:ident => $stored:ident { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $input {
            $($field: $ty),+
        }

        impl From<$input> for $stored {
            fn from(input: $input) -> Self {
                Self {
                    $($field: input.$field.into()),+
                }
            }
        }
    };
}

strict_input!(FarmMastersInput => FarmMasters {
    drops: bool,
});

// ! As stored rows: those from before the « Badges » one (a settings file exported then) take it.
#[derive(Deserialize)]
#[serde(transparent)]
struct FarmRowsInput(#[serde(deserialize_with = "super::farm::complete_rows")] Vec<FarmRow>);

impl From<FarmRowsInput> for Vec<FarmRow> {
    fn from(input: FarmRowsInput) -> Self {
        input.0
    }
}

strict_input!(FarmSettingsInput => FarmSettings {
    masters: FarmMastersInput,
    rows: FarmRowsInput,
    sort: FarmSort,
    campaign_order: Vec<String>,
    pinned_campaign_ids: Vec<String>,
    priority_categories: Vec<CategoryEntry>,
    skip_unfinishable: bool,
    rescue_ending: bool,
});

strict_input!(DropsSettingsInput => DropsSettings {
    auto_claim: bool,
    streamers_first: bool,
    followed_first: bool,
});

strict_input!(ExclusionSidesInput => ExclusionSides {
    drops: bool,
    channel_points: bool,
});

strict_input!(ExcludedCategoryInput => ExcludedCategory {
    category: CategoryEntry,
    sides: ExclusionSidesInput,
});

strict_input!(ExcludedWordInput => ExcludedWord {
    word: String,
    sides: ExclusionSidesInput,
});

strict_input!(ExcludedChannelInput => ExcludedChannel {
    id: String,
    login: String,
    display_name: String,
});

strict_input!(IgnoredEntryInput => IgnoredEntry {
    kind: IgnoredKind,
    id: String,
    campaign_id: Option<String>,
    name: Option<String>,
    category: Option<CategoryEntry>,
    sides: ExclusionSidesInput,
});

#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct ListInput<T>(Vec<T>);

impl<T: Into<U>, U> From<ListInput<T>> for Vec<U> {
    fn from(input: ListInput<T>) -> Self {
        input.0.into_iter().map(Into::into).collect()
    }
}

// ! An order from before a rule existed (a settings file exported then) takes it as stored ones do.
#[derive(Deserialize)]
#[serde(transparent)]
struct RuleOrderInput(
    #[serde(deserialize_with = "super::account::complete_rules")] Vec<PointsRule>,
);

impl From<RuleOrderInput> for Vec<PointsRule> {
    fn from(input: RuleOrderInput) -> Self {
        input.0
    }
}

strict_input!(ExclusionsInput => Exclusions {
    ignored: ListInput<IgnoredEntryInput>,
    categories: ListInput<ExcludedCategoryInput>,
    words: ListInput<ExcludedWordInput>,
    channels: ListInput<ExcludedChannelInput>,
});

fn spoken<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Option<u32>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PredictionSettingsInput {
    enabled: bool,
    strategy: Strategy,
    percentage: f64,
    max_points: u32,
    min_points: u32,
    timing: BetTiming,
    delay_seconds: u32,
    timing_percent: u8,
    stealth: bool,
    skip_unopposed: Option<bool>,
    percentage_gap: u8,
    min_bettors: u32,
    filter: Option<BetFilter>,
    filter_enabled: Option<bool>,
    min_odds: Option<f64>,
    min_odds_enabled: Option<bool>,
    // ! Absent: the write does not speak of it. `null`: removed.
    #[serde(default, deserialize_with = "spoken")]
    loss_limit: Option<Option<u32>>,
    loss_limit_enabled: Option<bool>,
    min_elapsed_seconds: u32,
    // ! One text rather than a list: what scripts of before the lists send.
    #[serde(alias = "outcome_title", deserialize_with = "list_or_text")]
    outcome_titles: Vec<OutcomeTitle>,
    #[serde(alias = "title_filter", deserialize_with = "list_or_text")]
    title_filters: Vec<TitleFilter>,
    rules: Vec<BetRule>,
}

impl From<PredictionSettingsInput> for PredictionSettings {
    fn from(input: PredictionSettingsInput) -> Self {
        Self {
            enabled: input.enabled,
            strategy: input.strategy,
            percentage: input.percentage,
            max_points: input.max_points,
            min_points: input.min_points,
            timing: input.timing,
            delay_seconds: input.delay_seconds,
            timing_percent: input.timing_percent,
            stealth: input.stealth,
            skip_unopposed: input.skip_unopposed.unwrap_or(true),
            percentage_gap: input.percentage_gap,
            min_bettors: input.min_bettors,
            filter: input.filter,
            filter_enabled: input.filter_enabled.unwrap_or(true),
            min_odds: input.min_odds,
            min_odds_enabled: input.min_odds_enabled.unwrap_or(true),
            loss_limit: input.loss_limit.flatten(),
            loss_limit_enabled: input.loss_limit_enabled.unwrap_or(true),
            loss_limit_unsaid: input.loss_limit.is_none(),
            loss_limit_switch_unsaid: input.loss_limit_enabled.is_none(),
            min_elapsed_seconds: input.min_elapsed_seconds,
            outcome_titles: input.outcome_titles,
            title_filters: input.title_filters,
            rules: input.rules,
        }
    }
}

strict_input!(BetStrategyInput => BetStrategy {
    id: String,
    name: String,
    real: bool,
    balance: u32,
    predictions: PredictionSettingsInput,
});

strict_input!(StreamerSettingsInput => StreamerSettings {
    login: String,
    enabled: bool,
    milestones: Vec<Milestone>,
    strategies: Vec<String>,
    record_predictions: bool,
});

strict_input!(FollowsSettingsInput => FollowsSettings {
    enabled: bool,
});

strict_input!(FollowSyncOptionsInput => FollowSyncOptions {
    strategies: Vec<String>,
});

strict_input!(FollowSyncSettingsInput => FollowSyncSettings {
    enabled: bool,
    interval: FollowSyncInterval,
    options: FollowSyncOptionsInput,
    revision: u32,
});

strict_input!(ChannelPointsSettingsInput => ChannelPointsSettings {
    enabled: bool,
    streamers: ListInput<StreamerSettingsInput>,
    strategies: ListInput<BetStrategyInput>,
    rule_order: RuleOrderInput,
    goal_priority: bool,
    subscriber_priority: bool,
    balance_priority: bool,
    balance_order: miner_kit::balances::BalanceOrder,
    prediction_history: bool,
    prediction_details: bool,
    prediction_retention: Option<HistoryRetention>,
    follows: FollowsSettingsInput,
    follow_sync: FollowSyncSettingsInput,
});

// ! `paused_until` and `dismissed_notices` are deliberately absent: only `Manager::pause_account`,
// `pause_all_accounts` and `dismiss_notice` may set them (see `set_account_settings`, which keeps
// the stored values no matter what a settings save sends).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AccountSettingsInput {
    enabled: bool,
    farm: FarmSettingsInput,
    drops: DropsSettingsInput,
    channel_points: ChannelPointsSettingsInput,
    exclusions: ExclusionsInput,
    slots_mode: SlotsMode,
    single_priority: Vec<SlotPurposeKind>,
    proxy: String,
    watch_idle_for_xp: bool,
    auto_open_cases: bool,
    sync_account: bool,
}

strict_input!(DiscordSettingsInput => DiscordSettings {
    enabled: bool,
    webhook_url: String,
    identity: bool,
});

strict_input!(TelegramSettingsInput => TelegramSettings {
    enabled: bool,
    bot_token: String,
    chat_id: String,
});

strict_input!(NtfySettingsInput => NtfySettings {
    enabled: bool,
    server: String,
    topic: String,
    token: String,
    allow_local: bool,
});

strict_input!(WebhookSettingsInput => WebhookSettings {
    enabled: bool,
    url: String,
    authorization: String,
    allow_local: bool,
});

strict_input!(NotificationEventsInput => NotificationEvents {
    drop_claimed: bool,
    drop_ready: bool,
    drop_progress: bool,
    campaign_set_aside: bool,
    drop_unlinked: bool,
    campaign_unlinked: bool,
    prediction_placed: bool,
    prediction_result: bool,
    betting_stopped: bool,
    chat_mention: bool,
    stream_online: bool,
    stream_offline: bool,
    session_expired: bool,
    errors: bool,
    update_available: bool,
    level_up: bool,
    reward_claimed: bool,
});

strict_input!(NotificationFormatInput => NotificationFormat {
    mode: NotificationMode,
    show_image: bool,
    templates: BTreeMap<String, String>,
});

strict_input!(DropMilestonesInput => DropMilestones {
    step: MilestoneStep,
    custom: Vec<u8>,
});

strict_input!(SummarySettingsInput => SummarySettings {
    enabled: bool,
    minutes: u16,
    time_zone: String,
    format: SummaryFormat,
    style: SummaryStyle,
    per_account: bool,
    virtual_bets: bool,
    virtual_picks: Option<Vec<SummaryPick>>,
});

strict_input!(SiteNotificationSettingsInput => SiteNotificationSettings {
    badge_obtained: bool,
    campaign_finished: bool,
    action_needed: bool,
    points_gain: bool,
    prediction_started: bool,
    prediction_ended: bool,
    prediction_won: bool,
    prediction_lost: bool,
});

strict_input!(NotificationSettingsInput => NotificationSettings {
    discord: DiscordSettingsInput,
    telegram: TelegramSettingsInput,
    ntfy: NtfySettingsInput,
    webhook: WebhookSettingsInput,
    system: bool,
    system_update: bool,
    browser: bool,
    events: NotificationEventsInput,
    site: SiteNotificationSettingsInput,
    language: String,
    format: NotificationFormatInput,
    drop_ready: DropReadyNotice,
    drop_milestones: DropMilestonesInput,
    summary: SummarySettingsInput,
    muted_accounts: Vec<String>,
});

strict_input!(QuietWindowSettingsInput => QuietWindowSettings {
    enabled: bool,
    start_minutes: u16,
    end_minutes: u16,
    time_zone: String,
});

strict_input!(LocalApiSettingsInput => LocalApiSettings {
    enabled: bool,
    port: u16,
    reach: LocalApiReach,
});

strict_input!(KeepAwakeSettingsInput => KeepAwakeSettings {
    enabled: bool,
    not_on_battery: bool,
});

strict_input!(GlobalSettingsInput => GlobalSettings {
    language: String,
    default_proxy: String,
    account_proxy: String,
    notifications: NotificationSettingsInput,
    close_action: CloseAction,
    start_minimized: bool,
    keep_awake: KeepAwakeSettingsInput,
    interface_scale: u16,
    update_interval: UpdateInterval,
    auto_lock: AutoLock,
    time_zone: String,
    date_format: DateFormat,
    clock_format: ClockFormat,
    history_retention: HistoryRetention,
    quiet_window: QuietWindowSettingsInput,
    local_api: LocalApiSettingsInput,
});

pub fn strict_account_settings<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<AccountSettings, D::Error> {
    AccountSettingsInput::deserialize(deserializer).map(Into::into)
}

pub fn strict_global_settings<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<GlobalSettings, D::Error> {
    GlobalSettingsInput::deserialize(deserializer).map(Into::into)
}

impl From<AccountSettingsInput> for AccountSettings {
    fn from(input: AccountSettingsInput) -> Self {
        Self {
            enabled: input.enabled,
            farm: input.farm.into(),
            drops: input.drops.into(),
            channel_points: input.channel_points.into(),
            exclusions: input.exclusions.into(),
            slots_mode: input.slots_mode,
            single_priority: input.single_priority,
            proxy: input.proxy,
            watch_idle_for_xp: input.watch_idle_for_xp,
            auto_open_cases: input.auto_open_cases,
            sync_account: input.sync_account,
            paused_until: None,
            dismissed_notices: std::collections::BTreeSet::new(),
        }
    }
}
