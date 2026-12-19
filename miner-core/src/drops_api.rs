use std::collections::HashMap;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::{Campaign, CampaignStatus, Category, Channel, TimedDrop};
use crate::error::{Error, Result};
use crate::requests::{address_target, RequestKind, RequestLog};

const CATALOG_PATH: &str = "drops/campaigns";

// ! The catalogue's own pace, signed in to kick-alerts.com; the allowance the
// API advertises to this caller (`ratelimit-policy`, anonymous when signed
// out) can only make it slower (`miner_kit::feed::refresh_interval`).
pub const CATALOG_REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2 * 60);

// ! Above the list's own refresh interval, so a list read just before the
// next fetch is still trusted for almost one more cycle.
const LIVE_CHANNELS_FRESH_MARGIN: std::time::Duration = std::time::Duration::from_secs(60);

// ! How long the catalogue's live channels are trusted: its schedule now (`refresh_interval`) and a margin.
pub fn live_channels_max_age(interval: std::time::Duration) -> SignedDuration {
    SignedDuration::try_from(interval + LIVE_CHANNELS_FRESH_MARGIN).unwrap_or_default()
}

pub(crate) fn catalog_url(base: &url::Url) -> String {
    let mut url = base.clone();

    if let Ok(mut segments) = url.path_segments_mut() {
        segments.pop_if_empty().extend(CATALOG_PATH.split('/'));
    }

    url.into()
}

// ! The site's root, never the catalogue: testing the proxy spends none of
// its quota, and carries no sign-in.
pub(crate) async fn test_proxy(
    proxy: &str,
    base: &url::Url,
    requests: RequestLog,
) -> Result<std::time::Duration> {
    let client = reqwest::Client::builder()
        .proxy(crate::kick::http::parse_proxy(proxy)?)
        .timeout(miner_kit::account::REQUEST_TIMEOUT)
        .build()
        .map_err(|e| Error::Network(e.to_string()))?;
    let started = std::time::Instant::now();
    let response = requests
        .start(RequestKind::ProxyTest, address_target(base.as_str()))
        .send(client.get(base.clone()))
        .await?;

    if !response.status().is_success() {
        return Err(Error::Status(response.status()));
    }

    Ok(started.elapsed())
}

pub(crate) fn site_host() -> Option<String> {
    crate::account::site_url().host_str().map(str::to_owned)
}

// ! The dashboard opens this address in a button with no variable in its
// label: an absolute URL on the product site (`account::is_site_url`), or
// dropped, so a crafted response can never point the button elsewhere.
pub(crate) fn valid_web_url(url: Option<String>) -> Option<String> {
    let url = url?;
    let parsed = url::Url::parse(&url).ok()?;

    crate::account::is_site_url(&parsed).then_some(url)
}

// ! An item's `version` goes up only when its content changes (never for its
// live channels, status or link): two answers with the same versions hold the
// same items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemVersion {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_at: Option<Timestamp>,
}

pub(crate) fn parse_item_version(record: &Value) -> Option<ItemVersion> {
    Some(ItemVersion {
        version: record["version"]
            .as_u64()
            .and_then(|version| u32::try_from(version).ok())?,
        changed_at: time(&record["changedAt"]),
    })
}

// ! `None` as soon as one item has no version: its content can then only be
// compared whole.
pub(crate) fn item_versions<'a>(
    keys: impl Iterator<Item = &'a str>,
    versions: &HashMap<String, ItemVersion>,
) -> Option<Vec<(&'a str, u32)>> {
    keys.map(|key| versions.get(key).map(|item| (key, item.version)))
        .collect()
}

#[derive(Debug, Clone)]
pub(crate) struct CampaignChannels {
    pub(crate) read_at: Timestamp,
    pub(crate) channels: Vec<Channel>,
}

pub(crate) fn note_left_out(list: &'static str, total: usize, kept: usize) {
    if kept < total {
        tracing::debug!(list, left_out = total - kept, "items of an answer left out");
    }
}

fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|v| !v.is_empty()).map(str::to_owned)
}

fn time(value: &Value) -> Option<Timestamp> {
    text(value)?.parse().ok()
}

// ! `liveChannels` carries no channel id (only slugs): the slug doubles as
// the catalogue-level id until `kick::channels::channel(slug)` confirms the
// real channel/livestream id for the viewer socket.
fn parse_live_channel(record: &Value, category: &Category) -> Option<Channel> {
    let slug = text(&record["slug"])?;
    let display_name = text(&record["displayName"]).unwrap_or_else(|| slug.clone());

    Some(Channel {
        id: slug.clone(),
        login: slug,
        display_name,
        avatar_url: text(&record["profileImageUrl"]),
        live: true,
        broadcast_id: None,
        viewers: record["viewers"].as_u64(),
        category: Some(category.clone()),
        title: None,
    })
}

// ! `liveChannelsReadAt` is `null` when the campaign was never read: a campaign
// with no entry here falls back to the miner's own lookup, same as a stale one.
pub(crate) fn parse_campaign_channels(
    record: &Value,
    category: &Category,
) -> Option<CampaignChannels> {
    let read_at = time(&record["liveChannelsReadAt"])?;
    let entries = record["liveChannels"].as_array();
    let total = entries.map_or(0, Vec::len);
    let channels: Vec<Channel> = entries
        .into_iter()
        .flatten()
        .filter_map(|entry| parse_live_channel(entry, category))
        .collect();

    note_left_out("catalogue live channels", total, channels.len());

    Some(CampaignChannels { read_at, channels })
}

fn parse_status(value: &Value) -> CampaignStatus {
    match text(value).as_deref() {
        Some("ACTIVE") => CampaignStatus::Active,
        Some("UPCOMING") => CampaignStatus::Upcoming,
        _ => CampaignStatus::Expired,
    }
}

// ! `files.kick.com` gives category and account pictures as full URLs; a
// reward's `imageUrl` is the one exception, a bare path on Kick's own CDN
// with no host (`drops/reward-image/<campaign>-<reward>.png`): absolutized
// here, the only place a reward's picture is parsed.
pub(crate) const KICK_CDN_HOST: &str = "ext.cdn.kick.com";

fn kick_cdn_image_url(raw: Option<String>) -> Option<String> {
    let raw = raw?;

    if raw.starts_with("http://") || raw.starts_with("https://") {
        Some(raw)
    } else {
        Some(format!("https://{KICK_CDN_HOST}/{raw}"))
    }
}

fn parse_benefit_kind(value: &Value) -> Option<crate::domain::BenefitKind> {
    match text(value).as_deref() {
        Some("BADGE") => Some(crate::domain::BenefitKind::Badge),
        Some("EMOTE") => Some(crate::domain::BenefitKind::Emote),
        Some("IN_GAME_ITEM") => Some(crate::domain::BenefitKind::InGameItem),
        _ => None,
    }
}

fn parse_reward(record: &Value) -> Option<TimedDrop> {
    let id = text(&record["id"])?;

    Some(TimedDrop {
        id: id.clone(),
        name: text(&record["name"]).unwrap_or_default(),
        starts_at: Timestamp::now(),
        ends_at: Timestamp::now(),
        required_minutes: record["requiredMinutes"].as_u64().map_or(0, |v| v as u32),
        current_minutes: 0,
        instance_id: Some(id.clone()),
        claimed: false,
        claimable: false,
        preconditions_met: None,
        benefits: vec![crate::domain::Benefit {
            id,
            name: text(&record["name"]).unwrap_or_default(),
            kind: parse_benefit_kind(&record["kind"]),
            image_url: kick_cdn_image_url(text(&record["imageUrl"])),
        }],
    })
}

// ! One item of `campaigns` (`KickDropCampaign`): the category inside it, the
// allowed channels by slug only when the campaign is restricted to them.
pub(crate) fn parse_campaign(record: &Value) -> Option<Campaign> {
    let id = text(&record["id"])?;
    let starts_at = time(&record["startAt"])?;
    let ends_at = time(&record["endAt"])?;
    let category_node = &record["category"];
    let category = Category {
        id: text(&category_node["id"])?,
        name: text(&category_node["name"]).unwrap_or_default(),
        slug: text(&category_node["slug"]),
        box_art_url: text(&category_node["imageUrl"]),
    };

    let rewards = record["drops"].as_array().map_or(&[][..], Vec::as_slice);
    let mut drops: Vec<TimedDrop> = rewards
        .iter()
        .filter_map(parse_reward)
        .map(|mut drop| {
            drop.starts_at = starts_at;
            drop.ends_at = ends_at;

            drop
        })
        .collect();

    note_left_out("catalogue rewards", rewards.len(), drops.len());
    drops.sort_by_key(|drop| drop.required_minutes);

    let channels = &record["channels"];
    let allowed_channels: Vec<String> = channels["allowed"]
        .as_array()
        .filter(|_| channels["isRestricted"].as_bool().unwrap_or(false))
        .map(|list| {
            list.iter()
                .filter_map(|channel| text(&channel["slug"]))
                .collect()
        })
        .unwrap_or_default();

    Some(Campaign {
        id,
        name: text(&record["name"]).unwrap_or_default(),
        image_url: category.box_art_url.clone(),
        category,
        categories: Vec::new(),
        status: parse_status(&record["status"]),
        linked: None,
        connect_url: text(&record["accountLinkUrl"]),
        web_url: valid_web_url(text(&record["webUrl"])),
        starts_at,
        ends_at,
        allowed_channels,
        live_channels: Vec::new(),
        live_channels_read_at: None,
        drops,
        in_inventory: false,
    })
}
