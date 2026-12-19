use super::*;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{AccountSettings, ExclusionList, ExclusionSide, PointsRule, StreamerSettings};
use crate::domain::{Campaign, Channel, PointsState};

// ! Declared in rank order: the derived `Ord` ranks the reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PointsReason {
    Subscribed,
    ListOrder,
    // ! A listed streamer one of whose reached milestones lowers it.
    MilestoneReached,
    // ! A followed channel, only for a slot no listed streamer takes.
    Followed,
}

// ! Where a channel stands in the points order: a followed channel after
// every listed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchTier {
    Listed,
    // ! A reached goal set to `LAST`: the « Goal reached » rule ranks it.
    Lowered,
    // ! A reached goal set to `ALONE`: watched only while no other
    // channel of the list is live.
    Alone,
    // ! A reached milestone set to `STOP`: not watched for its points.
    Stopped,
    Followed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PointsPause {
    // ! A campaign is mined: Kick credits a Drop only on a channel watched
    // alone, as one watched next to it takes its minutes.
    DropsSession,
    // ! An exclusion's channel points side covers the stream: its category, a
    // whole word of its live title, or a campaign it streams that is ignored there.
    Excluded,
}

impl PointsPause {
    pub fn describe(self) -> &'static str {
        match self {
            Self::DropsSession => "a Drops campaign is farmed on a channel watched alone",
            Self::Excluded => "an exclusion covers it on the channel points side",
        }
    }
}

// ! A live points channel left unwatched for this plan only: it keeps its
// place in the list and comes back once its stream changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PausedStreamer {
    pub login: String,
    // ! The campaign the stream carries, when one is the cause.
    pub campaign_id: Option<String>,
    pub pause: PointsPause,
    // ! The exclusion behind an `EXCLUDED` pause.
    pub excluded_by: Option<ExcludedBy>,
    // ! The excluded category's name or word the stream matched.
    pub matched: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StreamerState<'a> {
    pub settings: &'a StreamerSettings,
    pub tier: WatchTier,
    pub channel: Option<&'a Channel>,
    pub points: &'a PointsState,
}

#[derive(Debug, Clone, Copy)]
pub struct CurrentDrop<'a> {
    pub campaign_id: &'a str,
    pub channel_id: &'a str,
}

// ! A channel credits the campaign once it is live, in one of its
// categories, and (for an allow-listed campaign) named by it: Kick has no
// further per-broadcast "drops enabled" signal to rank by.
pub fn streams_for(campaign: &Campaign, channel: &Channel) -> bool {
    campaign.accepts_channel(&channel.login)
        && channel
            .category
            .as_ref()
            .is_some_and(|category| campaign.plays(category))
}

// ! Kick's view, not the queue's: a campaign set aside, excluded or held by
// the miner still takes the minutes while one of its drops is open.
fn takes_drops_session(campaign: &Campaign, channel: &Channel, now: Timestamp) -> bool {
    campaign.active_at(now)
        && streams_for(campaign, channel)
        && campaign
            .drops
            .iter()
            .any(|d| d.required_minutes > 0 && d.active_at(now) && !d.complete())
}

// ! Kick credits whatever a watched channel streams: the idle watch never
// opens on a stream that would farm a campaign the account keeps out of its
// Drops, excluded, with « Farm Drops » off, or left out of a row that
// takes only the pinned campaigns.
pub fn idle_refused<'a>(
    settings: &AccountSettings,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    channel: &Channel,
    now: Timestamp,
) -> bool {
    let input = FarmInput::new(settings, 0);

    campaigns.into_iter().any(|campaign| {
        takes_drops_session(campaign, channel, now)
            && (excluded(settings, campaign)
                || row_of(&input, campaign, now) == Err(LeftOutReason::NotPinned))
    })
}

// ! Whether the channel points side keeps this channel's points unwatched for
// an exclusion: its category, a whole word of its live title, or a campaign
// it streams that is ignored there. Shared with predictions
// (`bets::place_due_bets`): a bet never goes where this side would not watch
// either.
pub fn channel_points_excluded<'a>(
    settings: &AccountSettings,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    channel: &Channel,
    now: Timestamp,
) -> bool {
    stream_excluded(settings, channel).is_some()
        || campaigns.into_iter().any(|campaign| {
            takes_drops_session(campaign, channel, now)
                && ignored_on(settings, campaign, ExclusionSide::ChannelPoints)
        })
}

// ! A points channel read again right before its watch opens: one now
// covered by an exclusion's channel points side is left, like the plan leaves it.
pub fn points_refused<'a>(
    settings: &AccountSettings,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    channel: &Channel,
    now: Timestamp,
) -> bool {
    points_pause(settings, campaigns, channel, None, now).is_some()
}

// ! Why a live points channel stays unwatched: an exclusion's channel points
// side covers its stream (its category, a whole word of its title, or a
// campaign it streams ignored there), or a campaign is mined, its channel
// watched alone. Listed or followed alike.
pub(super) fn points_pause<'a>(
    settings: &AccountSettings,
    campaigns: impl IntoIterator<Item = &'a Campaign>,
    channel: &Channel,
    mined: Option<&'a Campaign>,
    now: Timestamp,
) -> Option<PausedStreamer> {
    let paused = |campaign_id: Option<&str>, pause, by: Option<(ExclusionList, Option<&str>)>| {
        PausedStreamer {
            login: channel.login.clone(),
            campaign_id: campaign_id.map(str::to_owned),
            pause,
            excluded_by: by.map(|(list, _)| ExcludedBy {
                list,
                side: ExclusionSide::ChannelPoints,
            }),
            matched: by.and_then(|(_, matched)| matched.map(str::to_owned)),
        }
    };

    if let Some((list, matched)) = stream_excluded(settings, channel) {
        return Some(paused(
            None,
            PointsPause::Excluded,
            Some((list, Some(matched))),
        ));
    }

    if let Some(campaign) = campaigns.into_iter().find(|campaign| {
        takes_drops_session(campaign, channel, now)
            && ignored_on(settings, campaign, ExclusionSide::ChannelPoints)
    }) {
        return Some(paused(
            Some(&campaign.id),
            PointsPause::Excluded,
            Some((ExclusionList::Ignored, None)),
        ));
    }

    mined.map(|mined| paused(Some(&mined.id), PointsPause::DropsSession, None))
}

// ! Why the mined campaign's watch moves to another of its streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChannelSwitch {
    // ! The watched stream is no longer among the campaign's live channels.
    Gone,
    // ! A channel of the streamer list, with "My streamers first" on.
    Listed,
}

fn listed(settings: &AccountSettings, channel: &Channel) -> bool {
    settings.drops.streamers_first
        && settings
            .channel_points
            .streamers
            .iter()
            .any(|s| s.enabled && s.login == channel.login)
}

// ! The watched stream stays while it is live in the campaign's category: a
// stream of the same rank never takes its place, and a fallback stream gives
// way only to one of the streamer list (it earns channel points too).
pub(super) fn pick_channel<'a>(
    settings: &AccountSettings,
    campaign: &Campaign,
    live: &'a [Channel],
    watching: Option<&str>,
    spread_rank: usize,
) -> Option<&'a Channel> {
    let eligible: Vec<&Channel> = live
        .iter()
        .filter(|c| c.live && streams_for(campaign, c))
        .collect();

    let best_kind = eligible.iter().map(|c| listed(settings, c)).max()?;
    let tied: Vec<&Channel> = eligible
        .iter()
        .copied()
        .filter(|c| listed(settings, c) == best_kind)
        .collect();
    let best = *tied.get(super::spread::spread_start_index(spread_rank, tied.len()))?;

    watching
        .and_then(|id| eligible.iter().copied().find(|c| c.id == id))
        .filter(|current| listed(settings, current) == best_kind)
        .or(Some(best))
}

pub(super) fn channel_switch(
    settings: &AccountSettings,
    campaign: &Campaign,
    live: &[Channel],
    watched: &str,
) -> ChannelSwitch {
    let current = live
        .iter()
        .find(|c| c.id == watched && c.live && streams_for(campaign, c));

    match current {
        Some(current) if !listed(settings, current) => ChannelSwitch::Listed,
        _ => ChannelSwitch::Gone,
    }
}

// ! The reason a rule of the viewing order takes a listed channel for, if it does. A channel
// whose milestone lowers it is the `MilestoneReached` rule's alone.
fn rule_takes(
    rule: PointsRule,
    settings: &AccountSettings,
    streamer: &StreamerState<'_>,
) -> Option<PointsReason> {
    match rule {
        PointsRule::Subscribed
            if settings.channel_points.subscriber_priority && streamer.points.subscribed =>
        {
            Some(PointsReason::Subscribed)
        }
        PointsRule::Subscribed | PointsRule::ListOrder | PointsRule::MilestoneReached => None,
    }
}

// ! (the taking rule's place, its reason, the list place).
type StreamerKey = (usize, PointsReason, usize);

// ! The live channels to watch for points, best first: a listed channel
// ranks by the first rule of `rule_order` that takes it (`ListOrder` takes
// the ones no other rule does), then by its place in the list. Followed
// channels come after every listed one.
pub fn rank_streamers<'a>(
    settings: &AccountSettings,
    streamers: &[StreamerState<'a>],
) -> Vec<(&'a Channel, PointsReason)> {
    let order = &settings.channel_points.rule_order;
    let after_rules = order.len();
    let live_channel = |s: &StreamerState<'a>| s.channel.filter(|c| c.live && s.settings.enabled);
    let others_live = streamers.iter().any(|s| {
        matches!(s.tier, WatchTier::Listed | WatchTier::Lowered) && live_channel(s).is_some()
    });
    let mut live: Vec<(StreamerKey, &Channel)> = streamers
        .iter()
        .enumerate()
        .filter(|(_, s)| match s.tier {
            WatchTier::Stopped => false,
            WatchTier::Alone => !others_live,
            _ => true,
        })
        .filter_map(|(index, s)| {
            let channel = live_channel(s)?;
            let place_of = |rule: PointsRule| {
                order
                    .iter()
                    .position(|listed| *listed == rule)
                    .unwrap_or(after_rules)
            };
            let (place, reason) = match s.tier {
                WatchTier::Alone | WatchTier::Stopped => {
                    (after_rules, PointsReason::MilestoneReached)
                }
                WatchTier::Followed => (after_rules, PointsReason::Followed),
                WatchTier::Lowered => (
                    place_of(PointsRule::MilestoneReached),
                    PointsReason::MilestoneReached,
                ),
                WatchTier::Listed => order
                    .iter()
                    .enumerate()
                    .find_map(|(place, rule)| {
                        rule_takes(*rule, settings, s).map(|reason| (place, reason))
                    })
                    .unwrap_or((place_of(PointsRule::ListOrder), PointsReason::ListOrder)),
            };

            Some(((place, reason, index), channel))
        })
        .collect();

    live.sort_by_key(|(key, _)| *key);

    live.into_iter()
        .map(|((_, reason, _), channel)| (channel, reason))
        .collect()
}
