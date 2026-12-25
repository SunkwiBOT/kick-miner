// ! The credentials the global settings hold, once, for both the length
// check (`&`) and their redaction (`&mut`).
macro_rules! secret_fields {
    ($settings:expr, $($borrow:tt)+) => {
        [
            ("default_proxy", $($borrow)+ $settings.default_proxy),
            ("account_proxy", $($borrow)+ $settings.account_proxy),
            ("discord.webhook_url", $($borrow)+ $settings.notifications.discord.webhook_url),
            ("telegram.bot_token", $($borrow)+ $settings.notifications.telegram.bot_token),
            ("telegram.chat_id", $($borrow)+ $settings.notifications.telegram.chat_id),
            ("webhook.url", $($borrow)+ $settings.notifications.webhook.url),
            ("webhook.authorization", $($borrow)+ $settings.notifications.webhook.authorization),
        ]
    };
}

mod account;
mod exclusions;
mod farm;
mod global;
mod input;

pub use account::*;
pub use exclusions::*;
pub use farm::*;
pub use global::*;
pub use input::*;

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};

pub use miner_kit::account::site_events::SiteNotificationSettings;
pub use miner_kit::notifications::{DiscordSettings, TelegramSettings, WebhookSettings};
pub use miner_kit::predictions::{
    BetFilter, BetRule, BetTiming, PredictionSettings, Strategy, VirtualStrategy,
};

// ! Kick credits at most 2 watched channels per account, a Drops channel
// counting as one of them, and one tracking event credits points, Drops and
// XP together: a channel watched next to the Drops one takes its minutes.
// So a mined campaign's channel is watched alone, and with none mined, up to
// the cap goes to points.
pub const KICK_DROPS_CHANNELS: u8 = 1;

pub const MAX_WATCHED_CHANNELS: u8 = 2;

// ! Miner Connect's address for the desktop app (`miner-connect/protocol/`,
// read from `CORE_LIMITS`, which the extension vendors): changing it breaks
// every extension already installed until it updates.
pub const KICK_LOGIN_DEFAULT_PORT: u16 = 48733;

// ! A one-time Miner Connect session's life: opened by « Add with Miner
// Connect », used once (`Manager::arm_kick_login`).
pub const KICK_LOGIN_SESSION_MINUTES: i64 = 10;

pub const MILESTONES_MAX: usize = 10;

// ! The most entries a settings list holds (farm list, pins, exclusions).
pub const LIST_MAX: usize = 1_000;

pub const MILESTONE_POINTS: RangeInclusive<u32> = 1..=100_000_000;

const TEXT_MAX_CHARS: usize = 2048;

const TIME_ZONE_MAX_CHARS: usize = 64;

const MINUTES_IN_DAY_MAX: u16 = 1439;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(repr(enum = name))]
pub enum ProxyScheme {
    Http,
    Https,
    Socks4,
    Socks4a,
    Socks5,
    Socks5h,
}

impl ProxyScheme {
    pub const ALL: [Self; 6] = [
        Self::Socks5h,
        Self::Socks5,
        Self::Socks4a,
        Self::Socks4,
        Self::Http,
        Self::Https,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
            Self::Socks4 => "socks4",
            Self::Socks4a => "socks4a",
            Self::Socks5 => "socks5",
            Self::Socks5h => "socks5h",
        }
    }
}

fn invalid(field: &str) -> Result<()> {
    Err(Error::InvalidRequest(format!("{field} is out of bounds")))
}

fn within<T: PartialOrd>(field: &str, value: T, bounds: &RangeInclusive<T>) -> Result<()> {
    if bounds.contains(&value) {
        return Ok(());
    }

    invalid(field)
}

fn short(field: &str, text: &str) -> Result<()> {
    if text.chars().count() > TEXT_MAX_CHARS {
        return invalid(field);
    }

    Ok(())
}

fn short_category_entry(field: &str, entry: &CategoryEntry) -> Result<()> {
    short(field, &entry.name)?;

    if let Some(id) = &entry.id {
        short(field, id)?;
    }

    if let Some(box_art_url) = &entry.box_art_url {
        short(field, box_art_url)?;
    }

    Ok(())
}
