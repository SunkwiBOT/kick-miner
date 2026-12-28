use super::*;

use jiff::{SignedDuration, Timestamp};
use miner_kit::rescue::{was_passed, Queue, QueuedCampaign};

// ! The queue as the kit's rescue reads it.
pub(super) struct FarmQueue<'a, R> {
    pub(super) input: &'a FarmInput<'a>,
    pub(super) farmed: Option<&'a str>,
    // ! Whether the campaign could be farmed right now.
    pub(super) ready: R,
    pub(super) now: Timestamp,
}

impl<R: Fn(&Campaign) -> bool> Queue<&Campaign> for FarmQueue<'_, R> {
    fn id<'c>(&self, campaign: &'c &Campaign) -> &'c str {
        &campaign.id
    }

    fn queued(&self, campaign: &&Campaign) -> QueuedCampaign {
        let farm = &self.input.settings.farm;

        QueuedCampaign {
            hold_minutes: hold(self.input, campaign, &self.input.ignored, self.now),
            ready: (self.ready)(campaign),
            stays_first: farm.campaign_order.contains(&campaign.id) || farm.pinned(&campaign.id),
            farmed: self.farmed == Some(campaign.id.as_str()),
        }
    }

    fn rewards(&self, campaign: &&Campaign, wait: SignedDuration) -> usize {
        let pauses = &self.input.pauses;

        campaign.rewards_from(pauses.after(self.now, wait), &self.input.ignored, pauses)
    }
}

// ! The minutes the campaign keeps the Drops slot once it is farmed: it leaves the queue with the last
// reward that fits, unless the ones that cannot finish are farmed too.
pub(super) fn hold(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    ignored: &[String],
    now: Timestamp,
) -> u32 {
    campaign.hold_minutes(
        now,
        ignored,
        &input.pauses,
        input.settings.farm.skip_unfinishable,
    )
}

// ! Why a campaign that could be farmed waits behind the one farmed now. `in_time`: it still gives a
// reward when its turn comes.
pub(super) fn waiting_block(
    rescued: &[String],
    natural: &[(&Campaign, Standing)],
    slots: &[Slot],
    waiting: &Campaign,
    in_time: bool,
) -> QueueBlock {
    let farmed = slots.iter().find_map(|slot| match &slot.purpose {
        SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id),
        _ => None,
    });
    let order = natural.iter().map(|(campaign, _)| campaign.id.as_str());

    if in_time && farmed.is_some_and(|farmed| was_passed(rescued, order, farmed, &waiting.id)) {
        QueueBlock::RescueFirst
    } else {
        QueueBlock::OneCampaignAtATime
    }
}
