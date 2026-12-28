mod filters;
mod queue;
mod rank;
mod spread;
mod streams;

pub use filters::*;
pub use queue::*;
pub use rank::*;
pub use spread::spread_start_index;
pub use streams::*;

use std::collections::HashMap;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{AccountSettings, SlotsMode, KICK_DROPS_CHANNELS};
use crate::domain::{Campaign, Category, Channel};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "SlotPurposeType")]
pub enum SlotPurpose {
    Drop {
        campaign_id: String,
        drop_id: String,
    },
    Points {
        reason: PointsReason,
    },
    // ! No Drops or channel-points target is running: watch a live channel
    // anyway so the account's level/XP and daily reward keep progressing
    // (`AccountSettings::watch_idle_for_xp`).
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SlotPurposeKind {
    Drop,
    Points,
    Idle,
}

impl SlotPurpose {
    pub fn kind(&self) -> SlotPurposeKind {
        match self {
            Self::Drop { .. } => SlotPurposeKind::Drop,
            Self::Points { .. } => SlotPurposeKind::Points,
            Self::Idle => SlotPurposeKind::Idle,
        }
    }

    pub fn same_watch(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Drop {
                    campaign_id: mine, ..
                },
                Self::Drop {
                    campaign_id: theirs,
                    ..
                },
            ) => mine == theirs,
            (Self::Points { reason: mine }, Self::Points { reason: theirs }) => mine == theirs,
            _ => false,
        }
    }

    pub fn keeps_stream(&self, next: &Self) -> bool {
        match (self, next) {
            (
                Self::Drop {
                    campaign_id: mine, ..
                },
                Self::Drop {
                    campaign_id: theirs,
                    ..
                },
            ) => mine == theirs,
            _ => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub channel: Channel,
    pub purpose: SlotPurpose,
}

// ! `SlotsMode::SingleChannel` hysteresis: a Drop this close to done finishes
// before the single slot changes side to channel points.
const SINGLE_HYSTERESIS_FINISH_MINUTES: u32 = 5;

pub fn plan<'a>(
    input: &FarmInput<'_>,
    campaigns: impl IntoIterator<Item = &'a Campaign> + Clone,
    aside: &HashMap<String, Timestamp>,
    live_by_campaign: &HashMap<String, Vec<Channel>>,
    streamers: &[StreamerState<'_>],
    current: Option<CurrentDrop<'_>>,
    now: Timestamp,
) -> Plan {
    let settings = input.settings;
    let slots = settings.slots();
    let mut plan = Plan::default();
    let mut used: Vec<String> = Vec::new();

    let (mut ranked, left_out) = rank_standings(input, campaigns.clone(), now);

    // ! `SlotsMode::SingleChannel` with channel points first: whether a live, unpaused points
    // channel is actually there to take the one slot right now, decided once before the campaign
    // block runs so campaigns below are blocked by it instead of silently racing it for the slot.
    let points_first = settings.slots_mode == SlotsMode::SingleChannel
        && settings.farms_points()
        && settings.single_priority_first() == SlotPurposeKind::Points;
    let points_available = points_first
        && rank_streamers(settings, streamers)
            .into_iter()
            // ! Followed channels are fillers only, tried once nothing on the account's own
            // list is farmable: they never take the single channel from Drops.
            .filter(|(channel, reason)| {
                !matches!(reason, PointsReason::Followed) && !input.is_own(channel)
            })
            .any(|(channel, _)| {
                points_pause(settings, campaigns.clone(), channel, None, now).is_none()
            });

    plan.left_out = left_out;

    let watching = |campaign: &Campaign| {
        current
            .filter(|current| current.campaign_id == campaign.id)
            .map(|current| current.channel_id)
    };
    let minable = |campaign: &Campaign| {
        let live = live_by_campaign
            .get(&campaign.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        !aside.contains_key(&campaign.id)
            && campaign
                .next_drop(now, &input.ignored, &input.priority)
                .is_some()
            && pick_channel(
                settings,
                campaign,
                live,
                None,
                input.spread_rank,
                input.own_channel,
            )
            .is_some()
    };

    let natural: Vec<(&Campaign, Standing)> = ranked.iter().map(|(c, _, s)| (*c, *s)).collect();

    // ! The campaign being mined keeps the slot over the ones of equal
    // standing ranked above it: an automatic order changing, or another
    // campaign of its category, never interrupts it.
    if let Some(current) = current {
        let viable = ranked
            .iter()
            .position(|(c, _, _)| c.id == current.campaign_id)
            .filter(|&index| {
                let (campaign, _, standing) = &ranked[index];
                let live = live_by_campaign
                    .get(&campaign.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);

                !aside.contains_key(current.campaign_id)
                    && pick_channel(
                        settings,
                        campaign,
                        live,
                        watching(campaign),
                        input.spread_rank,
                        input.own_channel,
                    )
                    .is_some()
                    && !ranked[..index]
                        .iter()
                        .any(|(c, _, above)| above < standing && minable(c))
            });

        if let Some(index) = viable {
            let item = ranked.remove(index);
            ranked.insert(0, item);

            // ! One more campaign is now ahead of those left out before its own place.
            for left in plan.left_out.iter_mut().filter(|_| index > 0) {
                if left.position <= index {
                    left.position += 1;
                }
            }
        }
    }

    let mut mining = false;
    let mut held: u32 = 0;

    for (campaign, reason, _) in ranked {
        let live = live_by_campaign
            .get(&campaign.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let mut item = QueueItem {
            campaign_id: campaign.id.clone(),
            name: campaign.name.clone(),
            category: campaign.category.clone(),
            reason,
            live_channels: live.iter().filter(|c| c.live).count(),
            remaining_minutes: campaign.remaining_minutes(now, &input.ignored),
            ends_at: campaign.ends_at,
            linked: campaign.linked,
            blocked: None,
            set_aside_until: None,
            set_aside_stall_minutes: None,
            expected_start: None,
            single_channel_finish_in: None,
        };

        if let Some(retry_at) = aside.get(&campaign.id).copied() {
            item.blocked = Some(QueueBlock::SetAside);
            item.set_aside_until = Some(retry_at);
            plan.queue.push(item);

            continue;
        }

        if let Some(own) = live
            .iter()
            .find(|channel| channel.live && input.is_own(channel) && streams_for(campaign, channel))
        {
            plan.own_channel_skipped = Some(own.login.clone());
        }

        let chosen = pick_channel(
            settings,
            campaign,
            live,
            watching(campaign),
            input.spread_rank,
            input.own_channel,
        );

        // ! This Drop is already mining and this close to done: single-channel hysteresis
        // finishes it before the slot changes side to channel points.
        let finishing = watching(campaign).is_some_and(|_| {
            campaign
                .next_drop(now, &input.ignored, &input.priority)
                .is_some_and(|drop| drop.remaining_minutes() <= SINGLE_HYSTERESIS_FINISH_MINUTES)
        });

        match (
            mining,
            chosen,
            campaign.next_drop(now, &input.ignored, &input.priority),
        ) {
            (false, Some(_), Some(_)) if points_available && !finishing => {
                // ! The single slot's channel-points side already has something live and
                // unpaused: it takes the slot this time, same as `OneCampaignAtATime` below
                // for a later campaign once one is mining, but for the whole single slot
                // instead of a campaign.
                mining = true;
                held = campaign.hold_minutes(now, &input.ignored);
                item.blocked = Some(QueueBlock::SinglePointsPriority);
            }
            (false, Some(channel), Some(drop)) => {
                mining = true;
                held = campaign.hold_minutes(now, &input.ignored);
                used.push(channel.id.clone());

                if points_available && finishing {
                    item.single_channel_finish_in = Some(drop.remaining_minutes());
                }

                if let Some(watched) = watching(campaign).filter(|id| *id != channel.id) {
                    plan.switch = Some(channel_switch(settings, campaign, live, watched));
                }

                plan.slots.push(Slot {
                    channel: channel.clone(),
                    purpose: SlotPurpose::Drop {
                        campaign_id: campaign.id.clone(),
                        drop_id: drop.id.clone(),
                    },
                });
            }
            (true, Some(_), _) => {
                item.blocked = Some(QueueBlock::OneCampaignAtATime);
                item.expected_start = Some(now + SignedDuration::from_secs(i64::from(held) * 60));
                held = held.saturating_add(campaign.hold_minutes(now, &input.ignored));
            }
            (true, None, _) => item.blocked = Some(QueueBlock::OneCampaignAtATime),
            (false, _, _) => item.blocked = Some(QueueBlock::NoLiveChannel),
        }

        plan.queue.push(item);
    }

    let mined = plan.slots.iter().find_map(|slot| match &slot.purpose {
        SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.as_str()),
        SlotPurpose::Points { .. } | SlotPurpose::Idle => None,
    });

    // ! Only a campaign of a higher standing is told: those of equal standing wait their turn by design.
    if let Some(mined) = mined.and_then(|id| natural.iter().find(|(c, _)| c.id == id)) {
        plan.passed_over = natural
            .iter()
            .filter(|(c, standing)| standing < &mined.1 && live_by_campaign.contains_key(&c.id))
            .map(|(c, _)| PassedOver {
                campaign_id: c.id.clone(),
                block: if aside.contains_key(&c.id) {
                    QueueBlock::SetAside
                } else if minable(c) {
                    QueueBlock::OneCampaignAtATime
                } else {
                    QueueBlock::NoLiveChannel
                },
            })
            .collect();
    }

    if settings.farms_points() {
        let mined = plan.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => {
                campaigns.clone().into_iter().find(|c| &c.id == campaign_id)
            }
            SlotPurpose::Points { .. } | SlotPurpose::Idle => None,
        });

        // ! A streamer kept out for the Drops session still holds the slot it
        // would take: only those the cap would let in are told as paused.
        let mut kept_out = 0;

        if let Some(own) = streamers
            .iter()
            .filter(|s| s.settings.enabled)
            .filter_map(|s| s.channel)
            .find(|channel| channel.live && input.is_own(channel))
        {
            plan.own_channel_skipped = Some(own.login.clone());
        }

        plan.points_paused.extend(
            streamers
                .iter()
                .filter(|s| s.tier == WatchTier::PointsOff && s.settings.enabled)
                .filter_map(|s| s.channel)
                .filter(|channel| channel.live && !input.is_own(channel))
                .map(|channel| PausedStreamer {
                    login: channel.login.clone(),
                    campaign_id: None,
                    pause: PointsPause::PointsOff,
                    excluded_by: None,
                    matched: None,
                }),
        );

        for (channel, reason) in rank_streamers(settings, streamers) {
            if input.is_own(channel) {
                continue;
            }

            if plan.slots.len() + kept_out >= slots {
                break;
            }

            if used.contains(&channel.id) {
                continue;
            }

            if let Some(paused) = points_pause(settings, campaigns.clone(), channel, mined, now) {
                if paused.pause == PointsPause::DropsSession {
                    kept_out += 1;
                }

                plan.points_paused.push(paused);

                continue;
            }

            used.push(channel.id.clone());
            plan.slots.push(Slot {
                channel: channel.clone(),
                purpose: SlotPurpose::Points { reason },
            });
        }
    }

    plan
}

// ! The XP watch is the account's only channel: it opens with nothing else
// planned, so never next to a Drop, and stays within Kick's cap.
pub fn idle_wanted(settings: &AccountSettings, planned: &[Slot]) -> bool {
    planned.is_empty() && settings.watch_idle_for_xp
}

// ! How many channels the account may watch right now: a mined campaign's
// channel is watched alone.
pub fn capacity<'a>(
    settings: &AccountSettings,
    watched: impl IntoIterator<Item = &'a SlotPurpose>,
) -> u32 {
    let mined = watched
        .into_iter()
        .any(|purpose| purpose.kind() == SlotPurposeKind::Drop);

    if mined {
        u32::from(KICK_DROPS_CHANNELS)
    } else {
        settings.slots() as u32
    }
}
