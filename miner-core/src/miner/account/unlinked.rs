use super::*;

use crate::config::FarmRowKind;
use crate::scheduler::LeftOutReason;

impl<T: KickApi> AccountMiner<T> {
    // ! Once per campaign the plan leaves out because its game account is not linked (the
    // unlinked row is off): only a campaign of a priority category, one the user made their own,
    // so every other unlinked campaign stays as quiet as the row says. The journal keeps it told
    // across restarts.
    pub(super) fn tell_campaigns_unlinked(&mut self, left_out: &[LeftOutCampaign]) {
        let priority = &self.settings.farm.priority_categories;
        let due: Vec<(String, String, String)> = left_out
            .iter()
            .filter(|left| {
                left.reason == LeftOutReason::NotLinked
                    && !self.unlinked_told.contains(&left.campaign_id)
            })
            .filter_map(|left| self.campaigns.get(&left.campaign_id))
            .filter(|campaign| {
                priority
                    .iter()
                    .any(|entry| scheduler::entry_matches(&campaign.category, entry))
            })
            .map(|campaign| {
                (
                    campaign.id.clone(),
                    campaign.name.clone(),
                    campaign.category.name.clone(),
                )
            })
            .collect();

        for (id, name, game) in due {
            self.unlinked_told.insert(id.clone());

            if self.told_campaign_unlinked_before(&id) {
                continue;
            }

            let event = self
                .emit(
                    EventKind::CampaignUnlinked,
                    format!("{name} ({game}) is not farmed: link the publisher account to farm its Drops"),
                )
                .context(EventContext {
                    campaign_name: Some(name),
                    category: Some(game),
                    farm_row: Some(FarmRowKind::PriorityCategories),
                    ..EventContext::campaign(id)
                });

            self.publish(event);
        }
    }

    fn told_campaign_unlinked_before(&self, campaign_id: &str) -> bool {
        self.context
            .store
            .told_campaign_unlinked(&self.id, campaign_id)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "the journal could not be read");

                false
            })
    }
}
