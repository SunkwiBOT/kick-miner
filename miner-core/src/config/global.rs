use super::*;

use miner_kit::tz::{DateOrder, MomentFormat};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};

pub use miner_kit::local_api::listen::LocalApiReach;
pub use miner_kit::notifications::{
    DiscordSettings, DropMilestones, NotificationFormat, NtfySettings, TelegramSettings,
    WebhookSettings,
};
pub use miner_kit::predictions::bets::SummaryPick;
pub use miner_kit::ready_drops::DropReadyNotice;
pub use miner_kit::summary::{SummaryFormat, SummarySettings, SummaryStyle};

impl GlobalSettings {
    // ! For a reader allowed to see the settings but not to change them (a
    // local API token without `settings:write`).
    pub fn hide_secrets(&mut self) {
        for (_, secret) in self.secrets_mut() {
            secret.clear();
        }
    }

    // ! Sealed at rest by the store, each under its own name.
    pub(crate) fn secrets_mut(&mut self) -> [(&'static str, &mut String); 10] {
        secret_fields!(self, &mut)
    }

    // ! The secrets are also where the miner connects or sends events
    // (proxy, notification targets): changing them is an admin's call.
    pub fn same_secrets(&self, other: &Self) -> bool {
        secret_fields!(self, &)
            .into_iter()
            .zip(secret_fields!(other, &))
            .all(|((_, mine), (_, theirs))| mine == theirs)
    }

    // ! Turning the auto-lock off or lengthening it keeps every idle session
    // and the unlocked desktop app open longer: an admin's call, like a proxy.
    pub fn weakens_auto_lock(&self, stored: &Self) -> bool {
        match (stored.auto_lock.idle_limit(), self.auto_lock.idle_limit()) {
            (Some(_), None) => true,
            (Some(before), Some(after)) => after > before,
            (None, _) => false,
        }
    }

    // ! What the desktop window does when closed and at start, and the computer it keeps awake:
    // only that window changes them, never a client of the HTTP server.
    pub fn keep_window_settings(&mut self, stored: &Self) {
        self.close_action = stored.close_action;
        self.start_minimized = stored.start_minimized;
        self.keep_awake = stored.keep_awake;
        self.interface_scale = stored.interface_scale;
    }

    // ! How a message writes a moment: the dashboard's own choices.
    pub fn moments(&self) -> MomentFormat {
        MomentFormat {
            zone: miner_kit::tz::display(&self.time_zone),
            order: match self.date_format {
                DateFormat::Auto => None,
                DateFormat::DayMonthYear => Some(DateOrder::DayMonthYear),
                DateFormat::MonthDayYear => Some(DateOrder::MonthDayYear),
                DateFormat::YearMonthDay => Some(DateOrder::YearMonthDay),
            },
            hour12: match self.clock_format {
                ClockFormat::Auto => None,
                ClockFormat::H24 => Some(false),
                ClockFormat::H12 => Some(true),
            },
        }
    }

    pub fn notification_language(&self) -> &str {
        if self.notifications.language == crate::i18n::AUTO {
            &self.language
        } else {
            &self.notifications.language
        }
    }

    pub fn validate(&self) -> Result<()> {
        let language = |value: &str| value == crate::i18n::AUTO || crate::i18n::is_known(value);

        if !language(&self.language) {
            return invalid("language");
        }

        if !miner_kit::interface_scale::is_interface_scale(self.interface_scale) {
            return invalid("interface_scale");
        }

        if !language(&self.notifications.language) {
            return invalid("notifications.language");
        }

        self.notifications
            .format
            .check(crate::notifications::variables)
            .map_err(|problem| Error::InvalidTemplate(problem.to_string()))?;

        if !self.notifications.drop_milestones.valid() {
            return invalid("notifications.drop_milestones");
        }

        if !self.notifications.summary.valid() {
            return invalid("notifications.summary");
        }

        let time_zone = self.time_zone.chars().count() <= TIME_ZONE_MAX_CHARS
            && self
                .time_zone
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c));

        if self.time_zone.is_empty() || !time_zone {
            return invalid("time_zone");
        }

        if miner_kit::tz::parse(&self.quiet_window.time_zone).is_none() {
            return invalid("quiet_window.time_zone");
        }

        within(
            "quiet_window.start_minutes",
            self.quiet_window.start_minutes,
            &(0..=MINUTES_IN_DAY_MAX),
        )?;
        within(
            "quiet_window.end_minutes",
            self.quiet_window.end_minutes,
            &(0..=MINUTES_IN_DAY_MAX),
        )?;
        within(
            "local_api.port",
            self.local_api.port,
            &miner_kit::local_api::listen::PORTS,
        )?;

        secret_fields!(self, &)
            .into_iter()
            .try_for_each(|(name, text)| short(name, text))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "NotificationEventsType")]
pub struct NotificationEvents {
    pub drop_claimed: bool,
    // ! A Drop that waits for the user, on an account with auto-claim off.
    pub drop_ready: bool,
    pub drop_progress: bool,
    pub campaign_set_aside: bool,
    // ! A Drop done but waiting for the publisher account the user alone can link.
    pub drop_unlinked: bool,
    // ! A campaign of a priority category not farmed for that same link.
    pub campaign_unlinked: bool,
    pub prediction_placed: bool,
    pub prediction_result: bool,
    // ! A channel's loss limit reached: betting stays off there until turned back on.
    pub betting_stopped: bool,
    pub chat_mention: bool,
    pub stream_online: bool,
    pub stream_offline: bool,
    pub session_expired: bool,
    pub errors: bool,
    pub update_available: bool,
    pub level_up: bool,
    pub reward_claimed: bool,
}

impl NotificationEvents {
    // ! By the field's own name, the key the app's templates are saved under.
    pub fn enabled(&self, key: &str) -> bool {
        match key {
            "drop_claimed" => self.drop_claimed,
            "drop_ready" => self.drop_ready,
            "drop_progress" => self.drop_progress,
            "campaign_set_aside" => self.campaign_set_aside,
            "drop_unlinked" => self.drop_unlinked,
            "campaign_unlinked" => self.campaign_unlinked,
            "prediction_placed" => self.prediction_placed,
            "prediction_result" => self.prediction_result,
            "betting_stopped" => self.betting_stopped,
            "chat_mention" => self.chat_mention,
            "stream_online" => self.stream_online,
            "stream_offline" => self.stream_offline,
            "session_expired" => self.session_expired,
            "errors" => self.errors,
            "update_available" => self.update_available,
            "level_up" => self.level_up,
            "reward_claimed" => self.reward_claimed,
            _ => false,
        }
    }
}

impl Default for NotificationEvents {
    fn default() -> Self {
        Self {
            drop_claimed: true,
            drop_ready: true,
            drop_progress: false,
            campaign_set_aside: true,
            drop_unlinked: true,
            campaign_unlinked: true,
            prediction_placed: true,
            prediction_result: true,
            betting_stopped: true,
            chat_mention: true,
            stream_online: false,
            stream_offline: false,
            session_expired: true,
            errors: true,
            update_available: true,
            level_up: true,
            reward_claimed: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "NotificationSettingsType")]
pub struct NotificationSettings {
    pub discord: DiscordSettings,
    pub telegram: TelegramSettings,
    pub ntfy: NtfySettings,
    pub webhook: WebhookSettings,
    pub system: bool,
    // ! A new version shows on the desktop even with `system` off: only this switch hides it.
    pub system_update: bool,
    // ! The web dashboard's own: every open dashboard shows the chosen events through the
    // browser's notifications, where the browser allows them. The desktop app has `system`.
    pub browser: bool,
    pub events: NotificationEvents,
    // ! The events sent to the product site, which notifies the user's devices: one switch each.
    pub site: SiteNotificationSettings,
    // ! The server's own language is per viewer: `AUTO` here is the container's, rarely set.
    pub language: String,
    // ! Discord's, Telegram's and ntfy's messages: in full, compact or the user's own lines.
    pub format: NotificationFormat,
    // ! Whether `events.drop_ready` tells each Drop, or a campaign once it is whole.
    pub drop_ready: DropReadyNotice,
    // ! The Drop progress worth a message, when `events.drop_progress` is on.
    pub drop_milestones: DropMilestones,
    // ! One message a day, on every target above that is on.
    pub summary: SummarySettings,
    // ! The accounts whose notifications are off, by id: a new account is notified.
    pub muted_accounts: Vec<String>,
}

impl NotificationSettings {
    pub fn reaches_someone(&self) -> bool {
        self.discord.enabled
            || self.telegram.enabled
            || self.ntfy.enabled
            || self.webhook.enabled
            || self.system
            || self.browser
    }
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            discord: DiscordSettings::default(),
            telegram: TelegramSettings::default(),
            ntfy: NtfySettings::default(),
            webhook: WebhookSettings::default(),
            system: false,
            system_update: true,
            browser: false,
            events: NotificationEvents::default(),
            site: SiteNotificationSettings::default(),
            language: crate::i18n::AUTO.into(),
            format: NotificationFormat::default(),
            drop_ready: DropReadyNotice::default(),
            drop_milestones: DropMilestones::default(),
            summary: SummarySettings::default(),
            muted_accounts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "QuietWindowSettingsType")]
pub struct QuietWindowSettings {
    pub enabled: bool,
    // ! Minutes since local midnight, in `time_zone` below.
    pub start_minutes: u16,
    pub end_minutes: u16,
    // ! A resolved IANA zone (never the `AUTO` sentinel used by
    // `GlobalSettings::time_zone`, which is a display-only preference): the
    // UI substitutes the device's zone before sending it, because the
    // server cannot see it (the published Docker image runs in UTC unless
    // `TZ` is set). Validated in `GlobalSettings::validate`.
    pub time_zone: String,
}

impl Default for QuietWindowSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            start_minutes: 60,
            end_minutes: 8 * 60,
            time_zone: "UTC".into(),
        }
    }
}

impl QuietWindowSettings {
    // ! A window from its start up to (not including) its end; one that
    // wraps past midnight (start after end) is active on either side of it.
    // An empty window (start == end) is never active.
    pub fn active_at(&self, now: Timestamp) -> bool {
        if !self.enabled {
            return false;
        }

        let minutes = miner_kit::tz::local_minutes_of_day(now, &self.time_zone);

        if self.start_minutes == self.end_minutes {
            false
        } else if self.start_minutes < self.end_minutes {
            (self.start_minutes..self.end_minutes).contains(&minutes)
        } else {
            minutes >= self.start_minutes || minutes < self.end_minutes
        }
    }

    // ! When the window under way ends, `None` outside it.
    pub fn ends_after(&self, now: Timestamp) -> Option<Timestamp> {
        self.active_at(now)
            .then(|| miner_kit::tz::next_minutes_of_day(now, &self.time_zone, self.end_minutes))
            .flatten()
    }

    // ! The windows to come until `until`, the one under way included.
    pub fn pauses(&self, now: Timestamp, until: Timestamp) -> miner_kit::pauses::Pauses {
        if !self.enabled {
            return miner_kit::pauses::Pauses::default();
        }

        miner_kit::pauses::Pauses::daily(
            now,
            until,
            &self.time_zone,
            self.start_minutes,
            self.end_minutes,
        )
    }
}

// ! Twitch Miner's is the one before: both desktop apps open theirs side by side.
pub const LOCAL_API_PORT_DEFAULT: u16 = 8091;

// ! The local API's switch, on by default: off, every token is refused as an
// unknown route would be. The desktop app also opens its own port while it is
// on, changed only by its window's own commands once the port is known to be
// free; a server answers on the dashboard's own address, switched from its
// dashboard (`POST /api/local-api/switch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "LocalApiSettingsType")]
pub struct LocalApiSettings {
    pub enabled: bool,
    pub port: u16,
    pub reach: LocalApiReach,
}

impl Default for LocalApiSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            port: LOCAL_API_PORT_DEFAULT,
            reach: LocalApiReach::ThisComputer,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "GlobalSettingsType")]
pub struct GlobalSettings {
    pub language: String,
    pub default_proxy: String,
    // ! Only for kick-alerts.com (catalogue, sign-in, stats): never an
    // account's Kick traffic, which keeps `default_proxy` or its own.
    pub account_proxy: String,
    pub notifications: NotificationSettings,
    pub close_action: CloseAction,
    pub start_minimized: bool,
    // ! The desktop app keeps the computer awake while an account farms.
    pub keep_awake: KeepAwakeSettings,
    // ! The desktop window's size in percent (`miner_kit::interface_scale`).
    pub interface_scale: u16,
    pub update_interval: UpdateInterval,
    pub auto_lock: AutoLock,
    pub time_zone: String,
    pub date_format: DateFormat,
    pub clock_format: ClockFormat,
    pub history_retention: HistoryRetention,
    pub quiet_window: QuietWindowSettings,
    pub local_api: LocalApiSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum DateFormat {
    #[default]
    Auto,
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ClockFormat {
    #[default]
    Auto,
    H24,
    H12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum HistoryRetention {
    #[default]
    Days30,
    Days90,
    Year1,
    Unlimited,
}

impl HistoryRetention {
    // ! Single source for the retention's day count: `max_age` and
    // `Snapshot.history_retention_days` both derive from it.
    pub fn days(self) -> Option<u32> {
        match self {
            Self::Days30 => Some(30),
            Self::Days90 => Some(90),
            Self::Year1 => Some(365),
            Self::Unlimited => None,
        }
    }

    pub fn max_age(self) -> Option<SignedDuration> {
        self.days()
            .map(|days| SignedDuration::from_secs(i64::from(days) * 86_400))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum UpdateInterval {
    AtStart,
    Minutes30,
    #[default]
    Hours1,
    Hours3,
    Hours6,
    Hours12,
    Hours24,
}

impl UpdateInterval {
    pub fn period(self) -> Option<std::time::Duration> {
        let minutes = match self {
            Self::AtStart => return None,
            Self::Minutes30 => 30,
            Self::Hours1 => 60,
            Self::Hours3 => 3 * 60,
            Self::Hours6 => 6 * 60,
            Self::Hours12 => 12 * 60,
            Self::Hours24 => 24 * 60,
        };

        Some(std::time::Duration::from_secs(minutes * 60))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum AutoLock {
    Never,
    Minutes1,
    #[default]
    Minutes5,
    Minutes10,
    Minutes15,
    Minutes30,
}

impl AutoLock {
    pub fn idle_limit(self) -> Option<std::time::Duration> {
        let minutes = match self {
            Self::Never => return None,
            Self::Minutes1 => 1,
            Self::Minutes5 => 5,
            Self::Minutes10 => 10,
            Self::Minutes15 => 15,
            Self::Minutes30 => 30,
        };

        Some(std::time::Duration::from_secs(minutes * 60))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum CloseAction {
    #[default]
    Ask,
    Quit,
    Tray,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            default_proxy: String::new(),
            account_proxy: String::new(),
            notifications: NotificationSettings::default(),
            close_action: CloseAction::Ask,
            start_minimized: false,
            keep_awake: KeepAwakeSettings::default(),
            interface_scale: miner_kit::interface_scale::DEFAULT_INTERFACE_SCALE,
            update_interval: UpdateInterval::Hours1,
            auto_lock: AutoLock::Minutes5,
            time_zone: miner_kit::tz::AUTO.into(),
            date_format: DateFormat::Auto,
            clock_format: ClockFormat::Auto,
            history_retention: HistoryRetention::Days30,
            quiet_window: QuietWindowSettings::default(),
            local_api: LocalApiSettings::default(),
        }
    }
}
