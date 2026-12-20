use super::*;

use jiff::Timestamp;

use crate::config::{AccountSettings, FarmSort};
use crate::domain::{BenefitKind, Campaign};

// ! What one ranking reads, worked out once per plan: the settings, the
// Drops it ignores, and the reward kinds in the rows' order.
pub struct FarmInput<'a> {
    pub settings: &'a AccountSettings,
    pub ignored: Vec<String>,
    pub priority: Vec<BenefitKind>,
    pub spread_rank: usize,
    // ! The account's own channel (its slug, `Channel::id`): Kick credits neither points nor Drops
    // on it, so no slot ever watches it.
    pub own_channel: Option<&'a str>,
}

impl<'a> FarmInput<'a> {
    pub fn new(settings: &'a AccountSettings, spread_rank: usize) -> Self {
        Self {
            settings,
            ignored: settings.ignored_drop_ids(),
            priority: settings.farm.reward_priority(),
            spread_rank,
            own_channel: None,
        }
    }

    pub fn with_own_channel(self, own_channel: &'a str) -> Self {
        Self {
            own_channel: Some(own_channel),
            ..self
        }
    }

    pub(super) fn is_own(&self, channel: &crate::domain::Channel) -> bool {
        self.own_channel
            .is_some_and(|own| channel.id.eq_ignore_ascii_case(own))
    }
}

// ! Why a campaign is left out, with the exclusion that keeps it out when
// one does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub reason: LeftOutReason,
    pub excluded_by: Option<ExcludedBy>,
}

impl From<LeftOutReason> for Refusal {
    fn from(reason: LeftOutReason) -> Self {
        Self {
            reason,
            excluded_by: None,
        }
    }
}

// ! (tier, place within the tier, « Then, order by », reward kind).
pub(super) type RankKey = (u8, i64, i64, usize);

fn sort_value(sort: FarmSort, campaign: &Campaign, now: Timestamp, ignored: &[String]) -> i64 {
    match sort {
        FarmSort::EndingSoonest => campaign.ends_at.as_second(),
        FarmSort::LowestRemaining => i64::from(campaign.remaining_minutes(now, ignored)),
    }
}

fn reward_rank(input: &FarmInput<'_>, campaign: &Campaign, now: Timestamp) -> usize {
    campaign
        .next_drop(now, &input.ignored, &input.priority)
        .map_or(input.priority.len(), |drop| {
            BenefitKind::rank_of(drop.benefits.iter().map(|b| b.kind), &input.priority)
        })
}

// ! A campaign is ranked (`Ok`) or left out for one reason: its rewards earned
// first, then a setting that excludes it, then what keeps it from being watched.
pub(super) fn rank_key(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(QueueReason, RankKey), Refusal> {
    let settings = input.settings;
    let farm = &settings.farm;
    let ignored = &input.ignored;
    let idle = campaign
        .next_drop(now, ignored, &input.priority)
        .is_none()
        .then(|| idle_reason(campaign, now, ignored));

    if let Some(reason) = idle.filter(|reason| reason.earned()) {
        return Err(reason.into());
    }

    if let Some(refusal) = exclusion(settings, campaign) {
        return Err(refusal);
    }

    if let Some(reason) = idle {
        return Err(reason.into());
    }

    if !campaign.active_at(now) {
        return Err(LeftOutReason::NotActive.into());
    }

    if farm.skip_unfinishable && !campaign.can_finish(now, ignored) {
        return Err(LeftOutReason::Unfinishable.into());
    }

    let by_hand = farm.campaign_order.iter().position(|id| id == &campaign.id);
    let sort = sort_value(farm.sort, campaign, now, ignored);
    let reward = reward_rank(input, campaign, now);

    match (by_hand, row_of(input, campaign, now)) {
        (Some(_), Err(LeftOutReason::NotPinned)) => Err(LeftOutReason::NotPinned.into()),
        (Some(index), _) => Ok((QueueReason::Ordered, (0, index as i64, 0, 0))),
        (None, Err(reason)) => Err(reason.into()),
        (None, Ok((kind, position, place))) => Ok((
            QueueReason::from(kind),
            (1 + position as u8, place, sort, reward),
        )),
    }
}

// ! Where the user's order puts a campaign: its tier (0 for the campaigns
// placed by hand, then one per row, in its order), then its place among
// those placed by hand or within its row. Campaigns of equal standing are
// ordered by « Then, order by ».
pub(super) type Standing = (u8, i64);

pub(super) type Ranked<'a> = (
    Vec<(&'a Campaign, QueueReason, Standing)>,
    Vec<LeftOutCampaign>,
);

// ! A campaign already over is neither ranked nor left out.
pub(super) fn rank_standings<'a>(
    input: &FarmInput<'_>,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    now: Timestamp,
) -> Ranked<'a> {
    let mut ranked: Vec<(&Campaign, QueueReason, RankKey)> = Vec::new();
    let mut left_out = Vec::new();

    for campaign in campaigns.into_iter().filter(|c| c.ends_at > now) {
        match rank_key(input, campaign, now) {
            Ok((reason, key)) => ranked.push((campaign, reason, key)),
            Err(refusal) => left_out.push(LeftOutCampaign {
                campaign_id: campaign.id.clone(),
                reason: refusal.reason,
                excluded_by: refusal.excluded_by,
            }),
        }
    }

    ranked.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.id.cmp(&b.0.id)));

    let ranked = ranked
        .into_iter()
        .map(|(c, reason, key)| (c, reason, (key.0, key.1)))
        .collect();

    (ranked, left_out)
}

pub fn rank_campaigns<'a>(
    input: &FarmInput<'_>,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    now: Timestamp,
) -> Vec<(&'a Campaign, QueueReason)> {
    rank_standings(input, campaigns, now)
        .0
        .into_iter()
        .map(|(c, reason, _)| (c, reason))
        .collect()
}
