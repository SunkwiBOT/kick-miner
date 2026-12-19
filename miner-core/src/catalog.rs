// ! Campaigns and their live channels come from this public catalogue, read
// once for every account.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::account::SiteAccount;
use crate::config::{dedup_category_entries, CategoryEntry, Exclusions, IgnoredKind};
use crate::domain::Campaign;
use crate::drops_api::{
    item_versions, note_left_out, parse_campaign, parse_campaign_channels, parse_item_version,
    CampaignChannels, ItemVersion, CATALOG_REFRESH_INTERVAL,
};
use crate::error::{Error, ErrorCode, Result};
use crate::requests::{RequestKind, RequestLog};
use miner_kit::feed::{FeedAnswer, FeedClient, FeedError};
use miner_kit::http::ReadError;

const MAX_CAMPAIGNS: usize = 3000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Catalog {
    pub campaigns: Vec<Campaign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<Timestamp>,
    // ! Each campaign's `version` and `changedAt`, by campaign id.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub versions: HashMap<String, ItemVersion>,
    // ! The gap between two reads the API's `ratelimit-policy` last allowed, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowance_seconds: Option<u64>,
    #[serde(skip)]
    pub problem: Option<ErrorCode>,
    #[serde(skip)]
    pub(crate) live_channels: HashMap<String, CampaignChannels>,
}

impl Catalog {
    fn item_versions(&self) -> Option<Vec<(&str, u32)>> {
        item_versions(
            self.campaigns.iter().map(|campaign| campaign.id.as_str()),
            &self.versions,
        )
    }
}

impl FeedAnswer for Catalog {
    const NAME: &'static str = "catalogue";
    const CACHE_KEY: &'static str = "catalog_cache";
    type Kind = RequestKind;

    const KIND: RequestKind = RequestKind::Catalog;
    const REFRESH_INTERVAL: Duration = CATALOG_REFRESH_INTERVAL;
    const MANUAL_REFRESH_GAP: Duration = CATALOG_REFRESH_INTERVAL;

    fn parse(payload: &Value) -> std::result::Result<Self, FeedError> {
        parse_catalog(payload).map_err(|error| FeedError::Invalid(error.to_string()))
    }

    fn count(&self) -> usize {
        self.campaigns.len()
    }

    fn fetched_at(&self) -> Option<Timestamp> {
        self.fetched_at
    }

    fn mark_fetched(&mut self, at: Timestamp) {
        self.fetched_at = Some(at);
    }

    fn set_problem(&mut self, problem: Option<&FeedError>) {
        self.problem = problem.map(|problem| Error::from(problem.clone()).code());
    }

    fn allowance(&self) -> Option<Duration> {
        self.allowance_seconds.map(Duration::from_secs)
    }

    fn set_allowance(&mut self, allowance: Option<Duration>) {
        self.allowance_seconds = allowance.map(|allowance| allowance.as_secs());
    }

    // ! `liveChannels` refreshes every poll regardless, so only a change to
    // the campaigns themselves counts as a meaningful update: their versions
    // when every one has its own, else their whole content. A status read
    // from the dates changes no version.
    fn meaningfully_changed(&self, previous: &Self) -> bool {
        match (self.item_versions(), previous.item_versions()) {
            (Some(now), Some(before)) => {
                now != before
                    || self
                        .campaigns
                        .iter()
                        .zip(&previous.campaigns)
                        .any(|(a, b)| a.status != b.status)
            }
            _ => self.campaigns != previous.campaigns,
        }
    }
}

pub type CatalogClient = FeedClient<Catalog>;

// ! Signed in, the request carries the kick-alerts.com token (a wider limit,
// counted per application); signed out, it stays anonymous.
pub fn catalog_client(
    requests: RequestLog,
    site_account: &Arc<SiteAccount>,
) -> Result<CatalogClient> {
    let config = site_account.config();

    Ok(FeedClient::new(
        &crate::drops_api::catalog_url(&config.base_url),
        requests,
        &config.user_agent,
        &[("x-install-id", config.install_id.clone())],
        &site_account.route(),
        Some(site_account.clone()),
    )?)
}

pub fn parse_catalog(payload: &Value) -> Result<Catalog> {
    let records = payload["campaigns"]
        .as_array()
        .ok_or_else(|| Error::InvalidResponse("catalogue campaigns must be a list".into()))?;

    if records.len() > MAX_CAMPAIGNS {
        return Err(ReadError::TooLarge.into());
    }

    let mut campaigns = Vec::new();
    let mut live_channels = HashMap::new();
    let mut versions = HashMap::new();

    for record in records {
        let Some(mut campaign) = parse_campaign(record) else {
            continue;
        };

        if let Some(channels) = parse_campaign_channels(record, &campaign.category) {
            campaign.live_channels = channels.channels.clone();
            campaign.live_channels_read_at = Some(channels.read_at);
            live_channels.entry(campaign.id.clone()).or_insert(channels);
        }

        if let Some(version) = parse_item_version(record) {
            versions.entry(campaign.id.clone()).or_insert(version);
        }

        campaigns.push(campaign);
    }

    note_left_out("catalogue campaigns", records.len(), campaigns.len());

    // ! The catalogue can list a campaign more than once: the interface keys its
    // lists by id.
    let mut seen: HashSet<String> = HashSet::new();

    campaigns.retain(|campaign| seen.insert(campaign.id.clone()));
    campaigns.sort_by(|a, b| a.ends_at.cmp(&b.ends_at).then_with(|| a.id.cmp(&b.id)));

    let now = Timestamp::now();

    Ok(Catalog {
        campaigns,
        read_at: Some(now),
        updated_at: payload["refreshedAt"]
            .as_str()
            .and_then(|v| v.parse::<Timestamp>().ok()),
        fetched_at: Some(now),
        versions,
        allowance_seconds: None,
        problem: None,
        live_channels,
    })
}

// ! Fills in the id and image an entry added before its category ever ran a
// campaign is still missing, and refreshes a
// stored image once the catalogue's own differs: never a new request, only
// what the catalogue already holds from its regular refresh. Duplicates go
// through `dedup_category_entries`, with or without a running campaign.
fn complete_category_entry(entry: &mut CategoryEntry, campaigns: &[Campaign]) -> bool {
    let found = match entry.id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => campaigns.iter().find(|c| c.category.id == id),
        None => campaigns
            .iter()
            .find(|c| c.category.name.eq_ignore_ascii_case(entry.name.trim())),
    };
    let Some(campaign) = found else {
        return false;
    };
    let mut changed = false;

    if entry.id.is_none() {
        entry.id = Some(campaign.category.id.clone());
        changed = true;
    }

    if campaign.category.box_art_url.is_some() && entry.box_art_url != campaign.category.box_art_url
    {
        entry.box_art_url = campaign.category.box_art_url.clone();
        changed = true;
    }

    changed
}

pub fn complete_category_entries(entries: &mut Vec<CategoryEntry>, campaigns: &[Campaign]) -> bool {
    let changed = entries.iter_mut().fold(false, |changed, entry| {
        complete_category_entry(entry, campaigns) | changed
    });
    let before = entries.len();

    dedup_category_entries(entries);

    changed || entries.len() != before
}

// ! The categories of the exclusions completed like any list, two entries of
// one category merged; an ignored campaign or Drop takes its name, campaign
// and category from the catalogue while it is listed there.
pub fn complete_exclusions(exclusions: &mut Exclusions, campaigns: &[Campaign]) -> bool {
    let mut changed = false;

    for entry in &mut exclusions.categories {
        changed |= complete_category_entry(&mut entry.category, campaigns);
    }

    let before = exclusions.categories.len();

    for entry in std::mem::take(&mut exclusions.categories) {
        exclusions.add_category(entry);
    }

    changed |= exclusions.categories.len() != before;

    for entry in &mut exclusions.ignored {
        let found = campaigns.iter().find_map(|campaign| match entry.kind {
            IgnoredKind::Campaign => (campaign.id == entry.id).then_some((campaign, None)),
            IgnoredKind::Drop => campaign
                .drops
                .iter()
                .find(|drop| drop.id == entry.id)
                .map(|drop| (campaign, Some(drop))),
        });
        let Some((campaign, drop)) = found else {
            continue;
        };
        let name = drop.map_or(&campaign.name, |drop| &drop.name);
        let campaign_id = drop.map(|_| campaign.id.clone());
        let category = CategoryEntry {
            id: Some(campaign.category.id.clone()).filter(|id| !id.is_empty()),
            name: campaign.category.name.clone(),
            box_art_url: campaign.category.box_art_url.clone(),
        };

        if entry.name.as_ref() != Some(name)
            || entry.campaign_id != campaign_id
            || entry.category.as_ref() != Some(&category)
        {
            entry.name = Some(name.clone());
            entry.campaign_id = campaign_id;
            entry.category = Some(category);
            changed = true;
        }
    }

    let before = exclusions.ignored.len();

    for entry in std::mem::take(&mut exclusions.ignored) {
        exclusions.add_ignored(entry);
    }

    changed | (exclusions.ignored.len() != before)
}
