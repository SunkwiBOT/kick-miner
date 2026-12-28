use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use jiff::Timestamp;
use miner_kit::pauses::Pauses;
use miner_kit::sync::{read_locked, write_locked};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

// ! Where kick-alerts.com lists a category's campaigns.
pub(crate) const GAME_PAGES: &str = "/drops/";

// ! Kick's livestreams name a category without its picture: it comes from the other answers that
// hold it (the catalogue, a search, the categories an account keeps).
#[derive(Debug, Clone, Default)]
pub struct BoxArts(Arc<RwLock<HashMap<String, String>>>);

impl BoxArts {
    pub fn remember<'a>(&self, pairs: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) {
        let mut known = pairs
            .into_iter()
            .filter_map(|(id, url)| Some((id, url?)))
            .filter(|(id, _)| !id.is_empty())
            .peekable();

        if known.peek().is_none() {
            return;
        }

        let mut arts = write_locked(&self.0);

        for (id, url) in known {
            if arts.get(id).map(String::as_str) != Some(url) {
                arts.insert(id.to_owned(), url.to_owned());
            }
        }
    }

    pub fn remember_categories<'a>(&self, categories: impl IntoIterator<Item = &'a Category>) {
        self.remember(
            categories
                .into_iter()
                .map(|category| (category.id.as_str(), category.box_art_url.as_deref())),
        );
    }

    pub fn fill<'a>(&self, channels: impl IntoIterator<Item = &'a mut Channel>) {
        let arts = read_locked(&self.0);

        for category in channels
            .into_iter()
            .filter_map(|channel| channel.category.as_mut())
            .filter(|category| category.box_art_url.is_none())
        {
            category.box_art_url = arts.get(&category.id).cloned();
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "CategoryType")]
pub struct Category {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

impl Category {
    pub fn slug(&self) -> String {
        self.slug
            .clone()
            .unwrap_or_else(|| miner_kit::text::category_slug(&self.name))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum BenefitKind {
    Badge,
    Emote,
    InGameItem,
}

impl BenefitKind {
    pub const ALL: [Self; 3] = [Self::Badge, Self::Emote, Self::InGameItem];

    // ! The best (lowest) rank among a drop's benefits: a reward naming
    // several kinds is as wanted as its most wanted one; one with no kind
    // (Kick gives none for some rewards) ranks after every known kind.
    pub fn rank_of(kinds: impl Iterator<Item = Option<Self>>, priority: &[Self]) -> usize {
        kinds
            .map(|kind| {
                kind.and_then(|k| priority.iter().position(|p| *p == k))
                    .unwrap_or(priority.len())
            })
            .min()
            .unwrap_or(priority.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "BenefitType")]
pub struct Benefit {
    pub id: String,
    pub name: String,
    // ! Kick's `in_app_reward_type` mapped by drops-api; `None` for an
    // unknown or missing value, never guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kind: Option<BenefitKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "TimedDropType")]
pub struct TimedDrop {
    pub id: String,
    pub name: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub required_minutes: u32,
    #[serde(default)]
    pub current_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instance_id: Option<String>,
    #[serde(default)]
    pub claimed: bool,
    // ! Kick gives every drop its claim id from the start: only this field,
    // kept current by `rebuild_campaigns`, says the account's own progress
    // reached the reward's required minutes.
    #[serde(default)]
    pub claimable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preconditions_met: Option<bool>,
    #[serde(default)]
    pub benefits: Vec<Benefit>,
}

impl TimedDrop {
    pub fn complete(&self) -> bool {
        self.claimed || self.current_minutes >= self.required_minutes
    }

    // ! The single place deciding a Drop is claimable: Kick gives every Drop
    // its claim id from the start, so `instance_id` alone is no proof; the
    // account's own progress must also have reached `required_minutes`.
    pub fn is_claimable(&self) -> bool {
        !self.claimed && self.instance_id.is_some() && self.current_minutes >= self.required_minutes
    }

    pub fn remaining_minutes(&self) -> u32 {
        self.required_minutes.saturating_sub(self.current_minutes)
    }

    pub fn minutes_left(&self) -> u32 {
        if self.complete() {
            0
        } else {
            self.remaining_minutes()
        }
    }

    pub fn active_at(&self, now: Timestamp) -> bool {
        self.starts_at <= now && now < self.ends_at
    }

    pub fn minable(&self, excluded: &[String]) -> bool {
        !excluded.iter().any(|id| id == &self.id)
    }

    pub fn earnable(&self, now: Timestamp, excluded: &[String]) -> bool {
        !self.complete() && self.minable(excluded) && self.ends_at > now
    }

    // ! A watch moves it now.
    fn open(&self, now: Timestamp, excluded: &[String]) -> bool {
        !self.complete() && self.active_at(now) && self.minable(excluded)
    }
}

// ! In rank order: "linked first" mines a known link, then an unknown one, then a known lack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkStanding {
    Ready,
    Unknown,
    NotLinked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "UPPERCASE")]
#[ts(repr(enum = name))]
pub enum CampaignStatus {
    #[default]
    Active,
    Upcoming,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CampaignType")]
pub struct Campaign {
    pub id: String,
    pub name: String,
    pub category: Category,
    // ! The watch counts on any of the categories; `category` is the first.
    #[serde(default)]
    pub categories: Vec<Category>,
    pub status: CampaignStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub linked: Option<bool>,
    // ! Where the account links the campaign's game/category (Kick's
    // "Connect" page), surfaced as `NeedsAccountLink` by a claim that was
    // refused for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub connect_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    // ! From the public catalogue only: its category's page on kick-alerts.com, anchored to the campaign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web_url: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    // ! Empty means a global campaign: any live channel of its category counts.
    #[serde(default)]
    pub allowed_channels: Vec<String>,
    // ! From the catalogue's `liveChannels`/`liveChannelsReadAt`: channels it
    // saw live for this campaign a moment ago, refreshed on its own 5 min
    // schedule, not an exhaustive list.
    #[serde(default)]
    pub live_channels: Vec<Channel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub live_channels_read_at: Option<Timestamp>,
    #[serde(default)]
    pub drops: Vec<TimedDrop>,
    #[serde(default)]
    pub in_inventory: bool,
}

impl Campaign {
    // ! Kick answers a claim on a game the account has not connected with
    // `NeedsAccountLink`: the drop waits for the link.
    pub fn claims_delivered(&self) -> bool {
        self.linked != Some(false)
    }

    // ! `linked` stays unknown for a campaign the account never started, from the
    // public catalogue, until its progress or a claim attempt tells it either way.
    pub fn link_standing(&self) -> LinkStanding {
        match self.linked {
            Some(true) => LinkStanding::Ready,
            None => LinkStanding::Unknown,
            Some(false) => LinkStanding::NotLinked,
        }
    }

    pub fn active_at(&self, now: Timestamp) -> bool {
        self.status == CampaignStatus::Active && self.starts_at <= now && now < self.ends_at
    }

    pub fn finished(&self, now: Timestamp, excluded: &[String]) -> bool {
        self.drops.iter().any(TimedDrop::complete)
            && !self.drops.iter().any(|d| d.earnable(now, excluded))
    }

    pub fn remaining_minutes(&self, now: Timestamp, excluded: &[String]) -> u32 {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded))
            .map(TimedDrop::minutes_left)
            .max()
            .unwrap_or(0)
    }

    // ! The minutes the campaign keeps the drop slot from now on: its rewards
    // progress together, and a repeated one only holds it for its open period.
    // `fitting`: only the rewards that still fit count.
    pub fn hold_minutes(
        &self,
        now: Timestamp,
        excluded: &[String],
        pauses: &Pauses,
        fitting: bool,
    ) -> u32 {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded) && d.active_at(now) && !d.complete())
            .filter(|d| !fitting || self.fits(d, now, pauses))
            .map(|d| {
                let window = pauses.watched(now, d.ends_at.min(self.ends_at)).as_mins();

                d.remaining_minutes()
                    .min(u32::try_from(window).unwrap_or(u32::MAX))
            })
            .max()
            .unwrap_or(0)
    }

    // ! Kept while one reward still fits in its window: the shorter ones are not lost.
    pub fn can_finish(&self, now: Timestamp, excluded: &[String], pauses: &Pauses) -> bool {
        self.rewards_from(now, excluded, pauses) > 0
            || !self.drops.iter().any(|d| d.earnable(now, excluded))
    }

    // ! How many rewards still fit in their window for a watch that begins at `now`.
    pub fn rewards_from(&self, now: Timestamp, excluded: &[String], pauses: &Pauses) -> usize {
        self.drops
            .iter()
            .filter(|d| d.earnable(now, excluded) && self.fits(d, now, pauses))
            .count()
    }

    fn fits(&self, drop: &TimedDrop, now: Timestamp, pauses: &Pauses) -> bool {
        let window = pauses.watched(drop.starts_at.max(now), drop.ends_at.min(self.ends_at));

        i64::from(drop.remaining_minutes()) <= window.as_mins()
    }

    // ! The single progress counter Kick shares across every reward of the
    // campaign ranks the next unclaimed one by the account's reward-kind
    // priority first, then by fewest minutes left, then id for a stable
    // tie-break.
    pub fn next_drop(
        &self,
        now: Timestamp,
        excluded: &[String],
        priority: &[BenefitKind],
    ) -> Option<&TimedDrop> {
        self.drops
            .iter()
            .filter(|d| d.open(now, excluded))
            .min_by_key(|d| {
                (
                    BenefitKind::rank_of(d.benefits.iter().map(|b| b.kind), priority),
                    d.required_minutes,
                    d.id.clone(),
                )
            })
    }

    // ! A watch now earns a reward of that kind: Kick counts it for every open reward at once.
    pub fn leads_to(&self, kind: BenefitKind, now: Timestamp, excluded: &[String]) -> bool {
        self.rewards_led_to(kind, now, excluded).next().is_some()
    }

    pub fn rewards_led_to<'a>(
        &'a self,
        kind: BenefitKind,
        now: Timestamp,
        excluded: &'a [String],
    ) -> impl Iterator<Item = &'a TimedDrop> {
        self.drops
            .iter()
            .filter(move |d| d.open(now, excluded))
            .filter(move |d| d.benefits.iter().any(|b| b.kind == Some(kind)))
    }

    pub fn played(&self) -> impl Iterator<Item = &Category> {
        std::iter::once(&self.category).chain(
            self.categories
                .iter()
                .filter(move |category| category.id != self.category.id),
        )
    }

    pub fn plays(&self, category: &Category) -> bool {
        std::iter::once(&self.category)
            .chain(&self.categories)
            .any(|c| {
                c.id == category.id
                    || (!c.name.is_empty() && c.name.eq_ignore_ascii_case(&category.name))
            })
    }

    // ! The contract only ever gives slugs, never ids, for a campaign's
    // allow-listed channels (see `drops_api.rs`).
    pub fn accepts_channel(&self, login: &str) -> bool {
        self.allowed_channels.is_empty() || self.allowed_channels.iter().any(|slug| slug == login)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum StreakDayState {
    Kept,
    // ! Missed, then given back by a recharge the user spent on Kick.
    Recharged,
    Missed,
    // ! Today, not counted yet.
    Today,
    Coming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "StreakDayType")]
pub struct StreakDay {
    pub number: u32,
    pub state: StreakDayState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SearchCategoryType")]
pub struct SearchCategory {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "SearchChannelType")]
pub struct SearchChannel {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    pub live: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "ChannelType")]
pub struct Channel {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub live: bool,
    // ! The channel's current livestream id, used to tell two broadcasts of
    // the same channel apart and to open its viewer socket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub broadcast_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub viewers: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<Category>,
    // ! The live title, read with the stream: the channel points side of an
    // excluded word skips a channel whose title holds it as a whole word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[ts(rename = "PointsStateType")]
pub struct PointsState {
    pub balance: i64,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub earned_session: i64,
    #[serde(default)]
    pub subscribed: bool,
}
