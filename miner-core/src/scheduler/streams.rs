use super::*;

use std::cmp::Reverse;

use miner_kit::balances::{KeptBalances, LiveBalance};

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
    // ! A channel points goal of the user's under way there.
    Goal,
    Subscribed,
    Balance,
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
    // ! Read without channel points: not watched for them.
    PointsOff,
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
    // ! The account's own channel: Kick credits neither points nor Drops on it.
    OwnChannel,
    // ! The channel has its channel points off: watching it earns nothing.
    PointsOff,
}

impl PointsPause {
    pub fn describe(self) -> &'static str {
        match self {
            Self::DropsSession => "a Drops campaign is farmed on a channel watched alone",
            Self::Excluded => "an exclusion covers it on the channel points side",
            Self::OwnChannel => "it is the account's own channel",
            Self::PointsOff => "the channel turned its channel points off",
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
    pub goal_pending: bool,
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
                || row_of(&input, campaign, now)
                    .is_err_and(|refusal| refusal.reason == LeftOutReason::NotPinned))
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
    // ! A channel of the streamer list, or one higher in it, with "My streamers first" on.
    Listed,
    // ! A channel the account follows, with « prefer a channel the account follows » on.
    Followed,
}

// ! What ranks a stream above another for a campaign, the strongest last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ChannelRank {
    Other,
    Followed,
    // ! Its place in the streamer list, the highest first.
    Listed(Reverse<usize>),
}

pub(super) fn channel_rank(input: &FarmInput<'_>, channel: &Channel) -> ChannelRank {
    let settings = input.settings;
    let place = settings
        .channel_points
        .streamers
        .iter()
        .position(|s| s.enabled && s.login == channel.login)
        .filter(|_| settings.drops.streamers_first);

    if let Some(place) = place {
        ChannelRank::Listed(Reverse(place))
    } else if settings.drops.followed_first && input.followed.contains(channel.login.as_str()) {
        ChannelRank::Followed
    } else {
        ChannelRank::Other
    }
}

// ! What a change of stream may cost: the minute under way, and the first one of the next stream.
const SWITCH_COST: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

// ! A reward that would no longer fit after a change of stream the campaign can do without.
fn missed_by_switching(input: &FarmInput<'_>, campaign: &Campaign, now: Timestamp) -> bool {
    let rewards = |at| campaign.rewards_from(at, &input.ignored, &input.pauses);

    rewards(now + SWITCH_COST) < rewards(now)
}

// ! The watched stream stays while it is live in the campaign's category: a
// stream of the same rank never takes its place. A higher one takes its
// place at once, but one higher in the streamer list: never at the cost of a reward.
pub(super) fn pick_channel<'a>(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    live: &'a [Channel],
    watching: Option<&str>,
    now: Timestamp,
) -> Option<&'a Channel> {
    let eligible: Vec<&Channel> = live
        .iter()
        .filter(|c| c.live && !input.is_own(c) && streams_for(campaign, c))
        .collect();

    let best_rank = eligible.iter().map(|c| channel_rank(input, c)).max()?;
    let tied: Vec<&Channel> = eligible
        .iter()
        .copied()
        .filter(|c| channel_rank(input, c) == best_rank)
        .collect();
    let best = *tied.get(super::spread::spread_start_index(
        input.spread_rank,
        tied.len(),
    ))?;

    watching
        .and_then(|id| eligible.iter().copied().find(|c| c.id == id))
        .filter(|current| {
            channel_rank(input, current) == best_rank
                || (matches!(best_rank, ChannelRank::Listed(_))
                    && missed_by_switching(input, campaign, now))
        })
        .or(Some(best))
}

pub(super) fn channel_switch(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    live: &[Channel],
    watched: &str,
    next: &Channel,
) -> ChannelSwitch {
    let current = live
        .iter()
        .find(|c| c.id == watched && c.live && streams_for(campaign, c))
        .map(|current| channel_rank(input, current));

    match (current, channel_rank(input, next)) {
        (Some(current), next @ ChannelRank::Listed(_)) if current < next => ChannelSwitch::Listed,
        (Some(ChannelRank::Other), ChannelRank::Followed) => ChannelSwitch::Followed,
        _ => ChannelSwitch::Gone,
    }
}

// ! The live channels of the list the rules rank, with their balances.
pub fn live_balances<'s>(
    streamers: &'s [StreamerState<'_>],
) -> impl Iterator<Item = LiveBalance<'s>> + Clone {
    streamers.iter().filter_map(|s| {
        let channel = s.channel.filter(|c| c.live && s.settings.enabled)?;

        matches!(s.tier, WatchTier::Listed | WatchTier::Lowered).then(|| LiveBalance {
            login: &s.settings.login,
            broadcast_id: channel.broadcast_id.as_deref(),
            balance: s.points.enabled.then_some(s.points.balance),
        })
    })
}

// ! Where a rule of the viewing order puts a channel of the list, lower first, and the reason it
// is watched for when the rule takes it. A channel its reached goal lowers is the
// `MilestoneReached` rule's alone: every other rule puts it last.
fn rule_rank(
    rule: PointsRule,
    settings: &AccountSettings,
    streamer: &StreamerState<'_>,
    place: usize,
    balances: Option<&KeptBalances>,
) -> (usize, Option<PointsReason>) {
    let lowered = streamer.tier == WatchTier::Lowered;

    match rule {
        PointsRule::Goal
            if !lowered && settings.channel_points.goal_priority && streamer.goal_pending =>
        {
            (0, Some(PointsReason::Goal))
        }
        PointsRule::Subscribed
            if !lowered
                && settings.channel_points.subscriber_priority
                && streamer.points.subscribed =>
        {
            (0, Some(PointsReason::Subscribed))
        }
        PointsRule::Balance if !lowered && settings.channel_points.balance_priority => balances
            .and_then(|kept| {
                kept.rank(
                    &streamer.settings.login,
                    settings.channel_points.balance_order,
                )
            })
            .map_or((usize::MAX, None), |rank| {
                (rank, Some(PointsReason::Balance))
            }),
        PointsRule::ListOrder if !lowered => (place, Some(PointsReason::ListOrder)),
        PointsRule::MilestoneReached if lowered => (0, Some(PointsReason::MilestoneReached)),
        PointsRule::Balance | PointsRule::ListOrder => (usize::MAX, None),
        PointsRule::Goal | PointsRule::Subscribed | PointsRule::MilestoneReached => (1, None),
    }
}

const RULES: usize = PointsRule::ALL.len();

// ! (the list's channels first, then each fallback; each rule's rank in the user's order; the list
// place).
type StreamerKey = (usize, [usize; RULES], usize);

// ! The live channels to watch for points, best first: the channels of the list compare rule by
// rule down `rule_order`, a rule deciding only between the channels every rule above it ties, and
// each is watched for the first rule that takes it. Followed channels come after every listed one.
pub fn rank_streamers<'a, 'c>(
    input: &FarmInput<'_>,
    campaigns: impl IntoIterator<Item = &'c Campaign> + Clone,
    streamers: &[StreamerState<'a>],
    now: Timestamp,
) -> Vec<(&'a Channel, PointsReason)> {
    let settings = input.settings;
    let order = &settings.channel_points.rule_order;
    let live_channel = |s: &StreamerState<'a>| s.channel.filter(|c| c.live && s.settings.enabled);
    let alone = streamers
        .iter()
        .any(|s| s.tier == WatchTier::Alone && live_channel(s).is_some());
    // ! One the account cannot watch leaves the place to a channel kept for when it is alone.
    let others_live = alone
        && streamers
            .iter()
            .filter(|s| matches!(s.tier, WatchTier::Listed | WatchTier::Lowered))
            .filter_map(live_channel)
            .any(|channel| {
                !input.is_own(channel)
                    && points_pause(settings, campaigns.clone(), channel, None, now).is_none()
            });
    let mut live: Vec<(StreamerKey, (&'a Channel, PointsReason))> = streamers
        .iter()
        .enumerate()
        .filter(|(_, s)| match s.tier {
            WatchTier::Stopped | WatchTier::PointsOff => false,
            WatchTier::Alone => !others_live,
            _ => true,
        })
        .filter_map(|(index, s)| {
            let channel = live_channel(s)?;
            let mut ranks = [0; RULES];
            let (group, reason) = match s.tier {
                WatchTier::Listed | WatchTier::Lowered => {
                    let mut reason = None;

                    for (rank, rule) in ranks.iter_mut().zip(order) {
                        let (at, takes) = rule_rank(*rule, settings, s, index, input.balances);

                        *rank = at;
                        reason = reason.or(takes);
                    }

                    (0, reason.unwrap_or(PointsReason::ListOrder))
                }
                WatchTier::Alone | WatchTier::Stopped | WatchTier::PointsOff => {
                    (1, PointsReason::MilestoneReached)
                }
                WatchTier::Followed => (2, PointsReason::Followed),
            };

            Some(((group, ranks, index), (channel, reason)))
        })
        .collect();

    live.sort_unstable_by_key(|(key, _)| *key);

    live.into_iter().map(|(_, ranked)| ranked).collect()
}
