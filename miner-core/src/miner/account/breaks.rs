// ! The channels no slot watches though they are live: excluded for good, or left for a while.

use super::*;

use std::borrow::Cow;

use miner_kit::channel_breaks::store_key;

use crate::scheduler::Plan;

impl<T: KickApi> AccountMiner<T> {
    pub(super) fn kept_off(&self, channel_id: &str) -> bool {
        self.channel_breaks.holds(channel_id)
            || self.settings.exclusions.excludes_channel(channel_id)
    }

    // ! « Change channel »: another live one takes its place for a while.
    pub(super) async fn change_channel(&mut self, channel_id: &str) -> Result<()> {
        // ! Asked twice, by two dashboards or a client that tries again.
        if self.channel_breaks.holds(channel_id) {
            return Ok(());
        }

        if !self
            .slots
            .iter()
            .any(|slot| slot.channel.id == channel_id && slot.replaceable)
        {
            return Err(Error::NoOtherChannel);
        }

        let now = Timestamp::now();

        self.channel_breaks.begin(channel_id, now);
        self.store_channel_breaks();
        self.apply_plan(now).await;

        if self.channel_breaks.holds(channel_id) {
            Ok(())
        } else {
            Err(Error::NoOtherChannel)
        }
    }

    pub(super) fn end_channel_breaks(&mut self, now: Timestamp) {
        if self.channel_breaks.expire(now) {
            self.store_channel_breaks();
        }
    }

    // ! A channel left is watched again before its time once nothing takes its place. True when one
    // is, for the plan to be made again.
    pub(super) fn end_needless_break(
        &mut self,
        plan: &Plan,
        plan_again: impl Fn(&Self) -> Plan,
    ) -> bool {
        for id in self.channel_breaks.oldest_first() {
            let without = self.channel_breaks.without(&id);
            let breaks = std::mem::replace(&mut self.channel_breaks, without);

            if scheduler::left_empty(&self.settings, plan, &plan_again(self), &id) {
                self.store_channel_breaks();

                return true;
            }

            self.channel_breaks = breaks;
        }

        false
    }

    // ! The channels watched the account can leave: `change_channel` leaves one of these, and the same
    // plan without it leaves no place empty.
    pub(super) fn leavable(
        &mut self,
        plan: &Plan,
        now: Timestamp,
        plan_again: impl Fn(&Self) -> Plan,
    ) -> HashSet<String> {
        plan.slots
            .iter()
            .map(|slot| &slot.channel.id)
            .filter(|id| {
                let mut with = self.channel_breaks.clone();

                with.begin(id, now);

                let breaks = std::mem::replace(&mut self.channel_breaks, with);
                let without = plan_again(self);

                self.channel_breaks = breaks;

                !scheduler::left_empty(&self.settings, &without, plan, id)
            })
            .cloned()
            .collect()
    }

    // ! Why the user's own choice ends a watch.
    pub(super) fn left_by_choice(&self, channel_id: &str) -> Option<StopReason> {
        if self.settings.exclusions.excludes_channel(channel_id) {
            Some(StopReason::ExcludedChannel)
        } else if self.channel_breaks.holds(channel_id) {
            Some(StopReason::ChannelChanged)
        } else {
            None
        }
    }

    // ! A channel just rotated off a campaign for crediting nothing, or left for having no live to
    // watch, stays out until the cooldown passes.
    pub(super) fn set_aside_for(&self, campaign_id: &str, channel: &Channel) -> bool {
        self.unwatchable.contains_key(&channel.login)
            || self
                .cooled_channels
                .contains_key(&(campaign_id.to_owned(), channel.id.clone()))
    }

    // ! The live channels a plan can watch for each campaign.
    pub(super) fn watchable_live<'a>(
        &self,
        live: &'a HashMap<String, Vec<Channel>>,
    ) -> Cow<'a, HashMap<String, Vec<Channel>>> {
        let watchable = |campaign_id: &str, channel: &Channel| {
            !self.kept_off(&channel.id) && !self.set_aside_for(campaign_id, channel)
        };

        if live
            .iter()
            .all(|(id, channels)| channels.iter().all(|channel| watchable(id, channel)))
        {
            return Cow::Borrowed(live);
        }

        Cow::Owned(
            live.iter()
                .map(|(id, channels)| {
                    let channels = channels
                        .iter()
                        .filter(|channel| watchable(id, channel))
                        .cloned()
                        .collect();

                    (id.clone(), channels)
                })
                .collect(),
        )
    }

    // ! Whether a campaign without a channel to watch has live ones, all of them excluded.
    pub(super) fn only_excluded_live(
        &self,
        campaign_id: &str,
        live: &HashMap<String, Vec<Channel>>,
    ) -> bool {
        self.campaigns
            .get(campaign_id)
            .zip(live.get(campaign_id))
            .is_some_and(|(campaign, live)| {
                let mut counted = live
                    .iter()
                    .filter(|channel| channel.live && scheduler::streams_for(campaign, channel))
                    .peekable();

                counted.peek().is_some()
                    && counted.all(|channel| self.settings.exclusions.excludes_channel(&channel.id))
            })
    }

    fn store_channel_breaks(&self) {
        let stored = serde_json::to_string(&self.channel_breaks)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the channels left for a while could not be stored");
        }
    }
}
