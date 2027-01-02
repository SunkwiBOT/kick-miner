use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::FarmRowKind;
use crate::error::ErrorCode;
use crate::scheduler::{ExcludedBy, IdleReason, PointsPause, PointsReason, QueueBlock};
use miner_kit::account::site_events::SiteEventDetail;
use miner_kit::chosen_avatar::ChosenAvatar;
use miner_kit::predictions::{BetResult, Skip};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum EventKind {
    #[default]
    Info,
    Error,
    WatchStarted,
    WatchStopped,
    DropProgress,
    DropClaimed,
    CampaignFinished,
    // ! Drops an account with auto-claim off leaves to its user, or their reminder (`reminder`).
    DropReady,
    // ! The same, told only once nothing is left to watch in the campaign.
    CampaignReady,
    CampaignSetAside,
    CampaignRetried,
    // ! A drop watched to the end that Kick only gives once the game account is linked.
    DropUnlinked,
    // ! An active campaign of a priority category, not farmed because its game account is not
    // linked while the unlinked row is off: told once per campaign.
    CampaignUnlinked,
    PointsEarned,
    PointsSpent,
    PredictionPlaced,
    // ! A prediction let go without a bet, with its reason (`skip`): journal only.
    PredictionSkipped,
    PredictionResult,
    // ! A channel's bets have lost as much as the user allows: only the user turns them back on.
    BettingStopped,
    ChatMention,
    StreamOnline,
    StreamOffline,
    SessionExpired,
    LoginCompleted,
    LoginRefreshed,
    UpdateAvailable,
    VersionUpdated,
    Paused,
    Resumed,
    LevelUp,
    RewardClaimed,
    MilestoneReached,
}

impl EventKind {
    pub const ALL: [EventKind; 32] = [
        Self::Info,
        Self::Error,
        Self::WatchStarted,
        Self::WatchStopped,
        Self::DropProgress,
        Self::DropClaimed,
        Self::CampaignFinished,
        Self::DropReady,
        Self::CampaignReady,
        Self::CampaignSetAside,
        Self::CampaignRetried,
        Self::DropUnlinked,
        Self::CampaignUnlinked,
        Self::PointsEarned,
        Self::PointsSpent,
        Self::PredictionPlaced,
        Self::PredictionSkipped,
        Self::PredictionResult,
        Self::BettingStopped,
        Self::ChatMention,
        Self::StreamOnline,
        Self::StreamOffline,
        Self::SessionExpired,
        Self::LoginCompleted,
        Self::LoginRefreshed,
        Self::UpdateAvailable,
        Self::VersionUpdated,
        Self::Paused,
        Self::Resumed,
        Self::LevelUp,
        Self::RewardClaimed,
        Self::MilestoneReached,
    ];

    pub fn miner(self) -> Option<MinerKind> {
        match self {
            Self::DropProgress
            | Self::DropClaimed
            | Self::CampaignFinished
            | Self::DropReady
            | Self::CampaignReady
            | Self::CampaignSetAside
            | Self::CampaignRetried
            | Self::DropUnlinked
            | Self::CampaignUnlinked => Some(MinerKind::Drops),
            Self::PointsEarned
            | Self::PointsSpent
            | Self::PredictionPlaced
            | Self::PredictionSkipped
            | Self::PredictionResult
            | Self::BettingStopped
            | Self::ChatMention
            | Self::StreamOnline
            | Self::StreamOffline
            | Self::MilestoneReached => Some(MinerKind::Points),
            Self::LevelUp | Self::RewardClaimed => Some(MinerKind::Level),
            Self::Info
            | Self::Error
            | Self::WatchStarted
            | Self::WatchStopped
            | Self::SessionExpired
            | Self::LoginCompleted
            | Self::LoginRefreshed
            | Self::UpdateAvailable
            | Self::VersionUpdated
            | Self::Paused
            | Self::Resumed => None,
        }
    }

    pub fn follows_miner(self) -> bool {
        matches!(self, Self::WatchStarted | Self::WatchStopped)
    }

    // ! A generic Info or Error line carries no miner of its own: the miner
    // that logged it decides its category, exactly like WatchStarted/Stopped.
    pub fn generic(self) -> bool {
        matches!(self, Self::Info | Self::Error)
    }

    pub fn category(self, miner: Option<MinerKind>) -> EventCategory {
        let miner = if self.follows_miner() || self.generic() {
            miner
        } else {
            self.miner()
        };

        match miner {
            Some(MinerKind::Drops) => EventCategory::Drops,
            Some(MinerKind::Points) => EventCategory::Points,
            Some(MinerKind::Level) => EventCategory::Level,
            None => EventCategory::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Error => "ERROR",
            Self::WatchStarted => "WATCH_STARTED",
            Self::WatchStopped => "WATCH_STOPPED",
            Self::DropProgress => "DROP_PROGRESS",
            Self::DropClaimed => "DROP_CLAIMED",
            Self::CampaignFinished => "CAMPAIGN_FINISHED",
            Self::DropReady => "DROP_READY",
            Self::CampaignReady => "CAMPAIGN_READY",
            Self::CampaignSetAside => "CAMPAIGN_SET_ASIDE",
            Self::CampaignRetried => "CAMPAIGN_RETRIED",
            Self::DropUnlinked => "DROP_UNLINKED",
            Self::CampaignUnlinked => "CAMPAIGN_UNLINKED",
            Self::PredictionPlaced => "PREDICTION_PLACED",
            Self::PredictionSkipped => "PREDICTION_SKIPPED",
            Self::PredictionResult => "PREDICTION_RESULT",
            Self::BettingStopped => "BETTING_STOPPED",
            Self::ChatMention => "CHAT_MENTION",
            Self::PointsEarned => "POINTS_EARNED",
            Self::PointsSpent => "POINTS_SPENT",
            Self::StreamOnline => "STREAM_ONLINE",
            Self::StreamOffline => "STREAM_OFFLINE",
            Self::SessionExpired => "SESSION_EXPIRED",
            Self::LoginCompleted => "LOGIN_COMPLETED",
            Self::LoginRefreshed => "LOGIN_REFRESHED",
            Self::UpdateAvailable => "UPDATE_AVAILABLE",
            Self::VersionUpdated => "VERSION_UPDATED",
            Self::Paused => "PAUSED",
            Self::Resumed => "RESUMED",
            Self::LevelUp => "LEVEL_UP",
            Self::RewardClaimed => "REWARD_CLAIMED",
            Self::MilestoneReached => "MILESTONE_REACHED",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    pub fn in_recent(self) -> bool {
        !matches!(
            self,
            Self::DropProgress | Self::PointsEarned | Self::PointsSpent | Self::PredictionSkipped
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum MinerKind {
    Drops,
    Points,
    Level,
}

impl MinerKind {
    // ! The CSV export's English column value, as the dashboard's chip reads in English.
    pub fn export_name(self) -> &'static str {
        match self {
            Self::Drops => "Drops",
            Self::Points => "Points",
            Self::Level => "Level",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum EventCategory {
    Drops,
    Points,
    Level,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PauseReason {
    Scheduled,
    QuietWindow,
    // ! The account's proxy does not open with this data folder's settings
    // key: it never mines from the real address instead.
    UnreadableProxy,
}

// ! Why a watched stream stopped, told in the reader's language; `next`
// names the channel or campaign taking its place when there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum StopReason {
    StreamEnded,
    StreamRestarted,
    LeftCategory,
    LeftLiveChannels,
    NothingToWatch,
    ListedLive,
    FollowedLive,
    ComesFirst,
    LeftOrder,
    SetAside,
    NoLiveChannel,
    PointsDropsSession,
    PointsExcluded,
    // ! The channel is one of the excluded ones.
    ExcludedChannel,
    // ! The user asked for another channel.
    ChannelChanged,
    PlanChanged,
    Paused,
    SignInRequired,
    Stopped,
}

impl StopReason {
    pub fn describe(self, next: &str) -> String {
        match self {
            Self::StreamEnded => "the stream ended".to_owned(),
            Self::StreamRestarted => "the stream restarted".to_owned(),
            Self::LeftCategory => "the stream left the campaign's category".to_owned(),
            Self::LeftLiveChannels => "the stream left the campaign's live channels".to_owned(),
            Self::NothingToWatch => {
                "Kick shows it live but gives nothing to watch: tried again later".to_owned()
            }
            Self::ListedLive => format!("{next} of the channel list is live"),
            Self::FollowedLive => format!("{next}, which the account follows, is live"),
            Self::ComesFirst => format!("{next} comes first"),
            Self::LeftOrder => {
                "the campaign left the farming order: done, ignored or out of time".to_owned()
            }
            Self::SetAside => "Kick is not crediting it: set aside until it is retried".to_owned(),
            Self::NoLiveChannel => "no live channel offers the campaign".to_owned(),
            Self::PointsDropsSession => {
                "watching it would take the Drops minutes from the farmed campaign".to_owned()
            }
            Self::PointsExcluded => {
                "watching it would farm a campaign this account keeps out".to_owned()
            }
            Self::ExcludedChannel => "it is one of the excluded channels".to_owned(),
            Self::ChannelChanged => "another channel was asked for".to_owned(),
            Self::PlanChanged => "plan changed".to_owned(),
            Self::Paused => "paused".to_owned(),
            Self::SignInRequired => "sign-in required".to_owned(),
            Self::Stopped => "stopped".to_owned(),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::StreamEnded => "ev_stop_stream_ended",
            Self::StreamRestarted => "ev_stop_stream_restarted",
            Self::LeftCategory => "ev_stop_left_category",
            Self::LeftLiveChannels => "ev_stop_left_live_channels",
            Self::NothingToWatch => "ev_stop_nothing_to_watch",
            Self::ListedLive => "ev_stop_listed_live",
            Self::FollowedLive => "ev_stop_followed_live",
            Self::ComesFirst => "ev_stop_comes_first",
            Self::LeftOrder => "ev_stop_left_order",
            Self::SetAside => "ev_stop_set_aside",
            Self::NoLiveChannel => "ev_stop_no_live_channel",
            Self::PointsDropsSession => "ev_stop_points_drops_session",
            Self::PointsExcluded => "ev_stop_points_excluded",
            Self::ExcludedChannel => "ev_stop_excluded_channel",
            Self::ChannelChanged => "ev_stop_channel_changed",
            Self::PlanChanged => "ev_stop_plan_changed",
            Self::Paused => "ev_stop_paused",
            Self::SignInRequired => "ev_stop_sign_in_required",
            Self::Stopped => "ev_stop_stopped",
        }
    }
}

// ! A generic Info line the reader's language can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Notice {
    SessionValidAgain,
    // ! `required`: the goal the balance dropped under.
    GoalResumed,
    BetFailed,
    // ! `required`: by how many minutes this device's clock is off.
    ClockSkew,
    ChannelGone,
    // ! The system refuses to stay awake while accounts farm.
    KeepAwakeRefused,
    // ! `count`: the days of the streak that ends with the day (`ends_at`) unless today counts.
    StreakAtStake,
    // ! The Daily Reward is ready, but claiming it ends a streak a recharge can still save: `count`,
    // the streak's days, `ends_at`, when it is claimed all the same.
    RewardHeld,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "EventContextType", optional_fields)]
pub struct EventContext {
    // ! The platform's own name for the account; `account_nickname`, the user's for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_nickname: Option<String>,
    // ! The picture the user drew for the account; `account_avatar`, the platform's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_chosen_avatar: Option<ChosenAvatar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miner: Option<MinerKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    // ! The chatter who mentioned the account; `Info`'s own lines never set it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chatter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_slug: Option<String>,
    // ! Its page on the product site (`/drops/rust`), a notification's link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_aside_until: Option<Timestamp>,
    // ! When the campaign of Drops ready to claim ends, the first one of several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder: Option<bool>,
    // ! The first time this campaign is set aside: it could simply be the
    // account watching this Drop's stream itself, elsewhere, which Kick
    // never names outright (unlike Twitch's drop session answer).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>")]
    pub maybe_elsewhere: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watch_reason: Option<PointsReason>,
    // ! Where the channel watched for XP comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_reason: Option<IdleReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_block: Option<QueueBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_pause: Option<PointsPause>,
    // ! The exclusion behind an `EXCLUDED` points pause; a word's pause names
    // the word, a category's fills `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_by: Option<ExcludedBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    // ! An Error line's own problem, told in the reader's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<StopReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
    // ! The reward's picture; its name, when it is not a drop's, is `reward_name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rarity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<u32>,
    #[serde(skip)]
    #[ts(skip)]
    pub previous_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earned: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    // ! What the bet's side paid once its own stake was in the pool, as it was placed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bet_result: Option<BetResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<Skip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_won: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub staked: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_until: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_reason: Option<PauseReason>,
    // ! The row of « What to farm » that names the campaign as the user's own (its priority
    // categories) for a `CampaignUnlinked`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub farm_row: Option<FarmRowKind>,
}

impl EventContext {
    pub fn channel(login: impl Into<String>) -> Self {
        Self {
            channel: Some(login.into()),
            ..Self::default()
        }
    }

    pub fn campaign(campaign_id: impl Into<String>) -> Self {
        Self {
            campaign_id: Some(campaign_id.into()),
            ..Self::default()
        }
    }

    pub fn drop(campaign_id: impl Into<String>, drop_id: impl Into<String>) -> Self {
        Self {
            campaign_id: Some(campaign_id.into()),
            drop_id: Some(drop_id.into()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "MinerEventType")]
pub struct MinerEvent {
    #[serde(default)]
    pub id: u64,
    pub at: Timestamp,
    pub account_id: String,
    #[serde(default)]
    pub account_login: String,
    pub kind: EventKind,
    #[serde(default)]
    pub category: EventCategory,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    #[serde(default)]
    pub context: EventContext,
    // ! What the product site gets of this event, set where it happens (where
    // its ids are known); the manager sends each whose kind the user leaves on.
    #[serde(skip)]
    #[ts(skip)]
    pub site: Vec<SiteEventDetail>,
    // ! Kept in the journal and sent to the dashboard like any other event,
    // never pushed to Discord, Telegram, the webhook, the desktop or the
    // browser: a repeat of something already notified once.
    #[serde(default)]
    pub silent: bool,
}

impl MinerEvent {
    pub fn new(
        account_id: &str,
        account_login: &str,
        kind: EventKind,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: 0,
            at: Timestamp::now(),
            account_id: account_id.to_owned(),
            account_login: account_login.to_owned(),
            kind,
            category: kind.category(None),
            title: title.into(),
            detail: None,
            context: EventContext::default(),
            site: Vec::new(),
            silent: false,
        }
    }

    pub fn silent(mut self) -> Self {
        self.silent = true;
        self
    }

    pub fn restore_miner(&mut self) {
        if !self.kind.follows_miner() && self.context.miner.is_none() {
            self.context.miner = self.kind.miner();
        }
    }

    pub fn categorize(&mut self) {
        self.category = self.kind.category(self.context.miner);
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn context(mut self, context: EventContext) -> Self {
        self.context = context;
        self
    }

    pub fn site(mut self, detail: SiteEventDetail) -> Self {
        self.site.push(detail);
        self
    }

    // ! The account as the app and its notifications name it; empty for an event about none.
    pub fn account_label(&self) -> &str {
        let context = &self.context;

        [&context.account_nickname, &context.account_name]
            .into_iter()
            .flatten()
            .find(|name| !name.is_empty())
            .map_or(self.account_login.as_str(), String::as_str)
    }

    pub fn stored(&self) -> MinerEvent {
        let mut event = self.clone();
        let context = &mut event.context;

        context.account_name = None;
        context.account_nickname = None;
        context.account_chosen_avatar = None;
        context.account_avatar = None;
        context.channel_name = None;
        context.avatar = None;

        if !event.kind.follows_miner() && context.miner == event.kind.miner() {
            context.miner = None;
        }

        if event.kind == EventKind::DropProgress {
            event.title = String::new();
            context.campaign_name = None;
            context.category = None;
            context.category_slug = None;
            context.art = None;
            context.drop_name = None;
            context.reward = None;
        }

        event
    }
}
