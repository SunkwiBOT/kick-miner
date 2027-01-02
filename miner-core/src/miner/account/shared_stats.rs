// ! What this account records for the user's kick-alerts.com account, under
// its own `sync_account` switch; the sign-in is checked by `SiteAccount`.

use miner_kit::account::stats::MAX_MINUTES_PER_HOUR;

use super::*;
use crate::account::{ClaimEntry, Platform, StatsEntry, StatsKind};

fn kind_of(purpose: &SlotPurpose) -> StatsKind {
    match purpose {
        SlotPurpose::Drop { .. } => StatsKind::Drops,
        SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => StatsKind::Points,
    }
}

impl<T: KickApi> AccountMiner<T> {
    pub(super) fn share_watch(&mut self, slot_index: usize, credited: Duration) {
        if !self.settings.sync_account {
            return;
        }

        let slot = &mut self.slots[slot_index];

        slot.unshared_seconds += credited.as_secs();

        let minutes = slot.unshared_seconds / 60;

        if minutes == 0 {
            return;
        }

        slot.unshared_seconds %= 60;

        let minutes = u8::try_from(minutes)
            .unwrap_or(MAX_MINUTES_PER_HOUR)
            .min(MAX_MINUTES_PER_HOUR);
        let slot = &self.slots[slot_index];
        let entry = self.stats_entry(slot, kind_of(&slot.purpose), minutes, 0);

        self.context.site_account.record(&entry);
    }

    // ! Only a channel watched right now has the numeric id the stats key on.
    pub(super) fn share_points(&self, login: &str, earned: i64) {
        if !self.settings.sync_account {
            return;
        }

        let Some(slot) = self.slots.iter().find(|slot| slot.channel.login == login) else {
            tracing::debug!(account = %self.login, channel = %login, "points of a channel not watched left out of the stats");

            return;
        };
        let earned = u32::try_from(earned).unwrap_or(u32::MAX);
        let entry = self.stats_entry(slot, StatsKind::Points, 0, earned);

        self.context.site_account.record(&entry);
    }

    pub(super) fn share_claim(&self, campaign_id: &str, drop_id: &str, drop_name: &str) {
        if !self.settings.sync_account {
            return;
        }

        self.context.site_account.record_claim(&ClaimEntry {
            platform: Platform::Kick,
            platform_account_id: self.id.clone(),
            campaign_id: campaign_id.to_owned(),
            drop_id: drop_id.to_owned(),
            name: drop_name.to_owned(),
            claimed_at: Timestamp::now(),
        });
    }

    fn stats_entry(
        &self,
        slot: &ActiveSlot,
        kind: StatsKind,
        minutes: u8,
        points_earned: u32,
    ) -> StatsEntry {
        let category = match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => self
                .campaigns
                .get(campaign_id)
                .map(|campaign| &campaign.category),
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        }
        .or(slot.channel.category.as_ref());

        StatsEntry {
            platform: Platform::Kick,
            platform_account_id: self.id.clone(),
            platform_login: self.login.clone(),
            at: Timestamp::now(),
            kind,
            category_id: category
                .map(|category| category.id.clone())
                .filter(|id| !id.is_empty()),
            category_name: category
                .map(|category| category.name.clone())
                .filter(|name| !name.trim().is_empty()),
            channel_id: slot.channel_id.to_string(),
            channel_login: slot.channel.login.clone(),
            minutes,
            points_earned,
        }
    }
}
