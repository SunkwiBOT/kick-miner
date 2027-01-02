// ! The account's sheet for kick-alerts.com (`miner_kit::account::sheet`): every channel it
// watches, the campaign of its Drops slot with each drop's state, the problems its « Why? »
// tells and the queue after it. Built only while the account syncs; never a choice of the user's.

use super::*;

use miner_kit::account::sheet::{
    NextCampaign, ProblemCode, SheetCampaign, SheetDrop, SheetDropKind, SheetDropState,
    SheetProblem, SheetSlot, SlotPurpose as SheetPurpose, SlotReason,
};

use crate::domain::{BenefitKind, TimedDrop};
use crate::scheduler::{LeftOutReason, PointsReason, QueueReason};

impl<T: KickApi> AccountMiner<T> {
    pub(super) fn push_sheet(&self) {
        let sheet = if self.settings.sync_account {
            self.sheet()
        } else {
            AccountSheet::default()
        };

        self.sheet.send_if_modified(|current| {
            let changed = *current != sheet;

            *current = sheet;
            changed
        });
    }

    fn sheet(&self) -> AccountSheet {
        let drops_slot = self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop {
                campaign_id,
                drop_id,
            } => self
                .campaigns
                .get(campaign_id)
                .map(|campaign| (campaign, drop_id.as_str())),
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        });
        let next = self
            .last_queue
            .iter()
            .filter(|item| drops_slot.is_none_or(|(campaign, _)| campaign.id != item.campaign_id))
            .map(|item| NextCampaign {
                id: item.campaign_id.clone(),
                name: item.name.clone(),
                game_name: Some(item.category.name.clone()),
            })
            .take(miner_kit::account::sheet::MAX_SHEET_NEXT)
            .collect();

        AccountSheet {
            slots: self
                .slots
                .iter()
                .map(|slot| self.sheet_slot(slot))
                .collect(),
            campaign: drops_slot.map(|(campaign, drop_id)| self.sheet_campaign(campaign, drop_id)),
            problems: self.sheet_problems(),
            next,
        }
    }

    fn sheet_slot(&self, slot: &ActiveSlot) -> SheetSlot {
        let (purpose, reason, campaign) = match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => (
                SheetPurpose::Drops,
                self.last_queue
                    .iter()
                    .find(|item| &item.campaign_id == campaign_id)
                    .map(|item| queue_reason(item.reason)),
                self.campaigns.get(campaign_id),
            ),
            SlotPurpose::Points { reason } => {
                (SheetPurpose::Points, Some(points_reason(*reason)), None)
            }
            SlotPurpose::Idle { .. } => (SheetPurpose::Idle, None, None),
        };
        let category = campaign
            .map(|campaign| &campaign.category)
            .or(slot.channel.category.as_ref());

        SheetSlot {
            purpose,
            channel_id: slot.channel_id.to_string(),
            channel_login: slot.channel.login.clone(),
            live: slot.channel.live,
            viewers: slot.channel.viewers,
            category_id: category.map(|category| category.id.clone()),
            category_name: category.map(|category| category.name.clone()),
            watching_since: Some(slot.since),
            reason,
            campaign_id: campaign.map(|campaign| campaign.id.clone()),
            balance: self
                .streamer_points
                .get(&slot.channel.login)
                .and_then(|points| u64::try_from(points.balance).ok()),
        }
    }

    fn sheet_campaign(&self, campaign: &Campaign, farmed: &str) -> SheetCampaign {
        SheetCampaign {
            id: campaign.id.clone(),
            name: campaign.name.clone(),
            game_id: Some(campaign.category.id.clone()),
            game_name: Some(campaign.category.name.clone()),
            starts_at: Some(campaign.starts_at),
            ends_at: Some(campaign.ends_at),
            drops: campaign
                .drops
                .iter()
                .map(|drop| {
                    let problem = self.drop_problem(campaign, drop);
                    let state = match problem {
                        _ if drop.claimed => SheetDropState::Claimed,
                        Some(_) => SheetDropState::Blocked,
                        None if drop.id == farmed => SheetDropState::InProgress,
                        None => SheetDropState::Waiting,
                    };

                    SheetDrop {
                        id: drop.id.clone(),
                        name: drop.name.clone(),
                        kind: drop
                            .benefits
                            .first()
                            .and_then(|benefit| benefit.kind)
                            .map_or(SheetDropKind::Other, drop_kind),
                        required_minutes: drop.required_minutes,
                        current_minutes: drop.current_minutes,
                        state,
                        problem: problem.filter(|_| !drop.claimed),
                    }
                })
                .collect(),
        }
    }

    // ! A claim Kick refused or never delivered, or a drop watched to the end that waits for the
    // game account's link.
    fn drop_problem(&self, campaign: &Campaign, drop: &TimedDrop) -> Option<ProblemCode> {
        self.claims
            .claim_problem(&campaign.id, &drop.id)
            .or_else(|| {
                (drop.claimable && !drop.claimed && !campaign.claims_delivered())
                    .then_some(ProblemCode::AccountLinkRequired)
            })
    }

    // ! With « Unlinked categories » off, a publisher account left unlinked is the user's choice, no
    // problem, unless the account farms the campaign.
    fn link_awaited(&self, campaign: &Campaign) -> bool {
        !scheduler::unlinked_off(&self.settings, campaign)
            || self
                .last_queue
                .iter()
                .any(|item| item.campaign_id == campaign.id)
    }

    fn sheet_problems(&self) -> Vec<SheetProblem> {
        let problem = |code, campaign: &Campaign, drop: Option<&TimedDrop>| SheetProblem {
            code,
            campaign_id: Some(campaign.id.clone()),
            campaign_name: Some(campaign.name.clone()),
            game_name: Some(campaign.category.name.clone()),
            drop_id: drop.map(|drop| drop.id.clone()),
            drop_name: drop.map(|drop| drop.name.clone()),
            since: None,
            url: (code == ProblemCode::AccountLinkRequired)
                .then(|| campaign.connect_url.clone())
                .flatten(),
        };
        let left_out = self.last_left_out.iter().filter_map(|left| {
            let code = left_out_problem(left.reason)?;

            self.campaigns
                .get(&left.campaign_id)
                .map(|campaign| problem(code, campaign, None))
        });
        let mut campaigns: Vec<&Campaign> = self.campaigns.values().collect();

        campaigns.sort_by_key(|campaign| campaign.ends_at);

        let drops = campaigns.into_iter().flat_map(|campaign| {
            campaign.drops.iter().filter_map(move |drop| {
                let code = self
                    .drop_problem(campaign, drop)
                    .filter(|_| !drop.claimed)
                    .filter(|code| {
                        *code != ProblemCode::AccountLinkRequired || self.link_awaited(campaign)
                    })?;

                Some(problem(code, campaign, Some(drop)))
            })
        });

        // ! A Drop's own problem (a claim refused or never delivered, a link the claim waits for)
        // first: the sheet keeps the first 10, and the campaigns merely left out fill the rest.
        drops.chain(left_out).collect()
    }
}

fn queue_reason(reason: QueueReason) -> SlotReason {
    match reason {
        // ! The site knows no pin: the user's own pick either way.
        QueueReason::Ordered | QueueReason::Pinned => SlotReason::Ordered,
        QueueReason::PriorityCategories => SlotReason::PriorityCategories,
        QueueReason::Badges => SlotReason::Badges,
        QueueReason::InGameItems => SlotReason::InGameItems,
        QueueReason::Emotes => SlotReason::Emotes,
        QueueReason::Linked => SlotReason::Linked,
        QueueReason::Unlinked => SlotReason::Unlinked,
    }
}

fn points_reason(reason: PointsReason) -> SlotReason {
    match reason {
        PointsReason::Subscribed => SlotReason::Subscribed,
        // ! The site knows no reason of its own for a goal under way.
        PointsReason::Goal | PointsReason::Balance | PointsReason::ListOrder => {
            SlotReason::ListOrder
        }
        PointsReason::MilestoneReached => SlotReason::MilestoneReached,
        PointsReason::Followed => SlotReason::Followed,
    }
}

fn drop_kind(kind: BenefitKind) -> SheetDropKind {
    match kind {
        BenefitKind::Badge => SheetDropKind::Badge,
        BenefitKind::Emote => SheetDropKind::Emote,
        BenefitKind::InGameItem => SheetDropKind::InGameItem,
    }
}

// ! Only what keeps a campaign from being farmed against the user's will: a choice of theirs
// (ignored, filtered, a row or a master off, « Unlinked categories » included, not pinned) or a
// campaign done or not started is no problem.
fn left_out_problem(reason: LeftOutReason) -> Option<ProblemCode> {
    match reason {
        LeftOutReason::Unfinishable => Some(ProblemCode::Unfinishable),
        LeftOutReason::Finished
        | LeftOutReason::NotActive
        | LeftOutReason::Ignored
        | LeftOutReason::Filtered
        | LeftOutReason::Waiting
        | LeftOutReason::NotPinned
        | LeftOutReason::NotLinked
        | LeftOutReason::RowOff
        | LeftOutReason::MasterOff => None,
    }
}
