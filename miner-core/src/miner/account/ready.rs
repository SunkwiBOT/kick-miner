use super::*;

use crate::domain::LinkStanding;
use miner_kit::ready_drops::{ReadyNotice, ReadyNoticeKind, WaitingDrop};

pub(crate) fn store_key(account_id: &str) -> String {
    format!("ready_drops:{account_id}")
}

// ! A drop's id is its reward's: two campaigns can give the same one, each its own gain.
fn waiting_key(campaign_id: &str, drop_id: &str) -> String {
    format!("{campaign_id}/{drop_id}")
}

impl<T: KickApi> AccountMiner<T> {
    // ! Only for an account that leaves its Drops to its user: one claimed by the miner itself
    // is told once claimed.
    pub(super) fn tell_ready_drops(&mut self) {
        if self.settings.drops.auto_claim || self.progress_read_at.is_none() {
            return;
        }

        let now = Timestamp::now();
        let waiting = self.waiting_drops(now);
        let mode = *self.context.drop_ready.borrow();
        let campaigns = &self.campaigns;
        let before = self.ready_drops.clone();
        let notices = self.ready_drops.read(now, mode, &waiting, |key| {
            campaigns.values().any(|campaign| {
                campaign
                    .drops
                    .iter()
                    .any(|drop| drop.claimed && waiting_key(&campaign.id, &drop.id) == key)
            })
        });
        let events: Vec<MinerEvent> = notices
            .iter()
            .map(|notice| self.ready_event(notice))
            .collect();

        if self.ready_drops != before {
            self.store_ready_drops();
        }

        for event in events {
            self.publish(event);
        }
    }

    // ! The same Drops auto-claim would take: never an ignored one, nor one whose game account
    // is not linked.
    fn waiting_drops(&self, now: Timestamp) -> Vec<WaitingDrop> {
        let settings = &self.settings;
        let ignored = &settings.ignored_drop_ids();

        self.campaigns
            .values()
            .filter(|campaign| campaign.link_standing() != LinkStanding::NotLinked)
            .flat_map(|campaign| {
                let wanted = campaign
                    .drops
                    .iter()
                    .filter(|drop| scheduler::auto_claims(settings, campaign, drop, ignored));
                let campaign_ready = !wanted
                    .clone()
                    .any(|drop| !drop.claimable && drop.earnable(now, ignored));

                wanted
                    .filter(|drop| drop.claimable)
                    .map(move |drop| WaitingDrop {
                        key: waiting_key(&campaign.id, &drop.id),
                        campaign_id: campaign.id.clone(),
                        drop_id: drop.id.clone(),
                        ends_at: campaign.ends_at,
                        campaign_ready,
                    })
            })
            .collect()
    }

    fn ready_event(&mut self, notice: &ReadyNotice) -> MinerEvent {
        let reminder = notice.kind == ReadyNoticeKind::Reminder;
        let campaign = notice
            .campaign_id()
            .and_then(|campaign_id| self.campaigns.get(campaign_id));
        let drop = match notice.drops.as_slice() {
            [only] => campaign.and_then(|c| c.drops.iter().find(|drop| drop.id == only.drop_id)),
            _ => None,
        };
        let action = ActionEvent {
            reason: ActionReason::DropActionRequired,
            campaign_id: campaign.map(|campaign| campaign.id.clone()),
            campaign_name: campaign.map(|campaign| campaign.name.clone()),
            drop_name: drop.map(|drop| drop.name.clone()),
            url: None,
        };
        let context = EventContext {
            campaign_id: action.campaign_id.clone(),
            drop_id: drop.map(|drop| drop.id.clone()),
            drop_name: action.drop_name.clone(),
            count: u32::try_from(notice.drops.len()).ok(),
            ends_at: Some(notice.ends_at()),
            reminder: Some(reminder),
            ..EventContext::default()
        };
        let kind = match notice.kind {
            ReadyNoticeKind::CampaignReady => EventKind::CampaignReady,
            ReadyNoticeKind::Ready | ReadyNoticeKind::Reminder => EventKind::DropReady,
        };
        let title = if reminder {
            "Drops still to claim before their campaign ends"
        } else {
            "Drops ready to claim"
        };

        self.emit(kind, title)
            .context(context)
            .site(SiteEventDetail::ActionNeeded { action })
    }

    fn store_ready_drops(&self) {
        let stored = serde_json::to_string(&self.ready_drops)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.context
                    .store
                    .set_setting(&store_key(&self.id), &text)
                    .map_err(|error| error.to_string())
            });

        if let Err(error) = stored {
            tracing::warn!(account = %self.login, %error, "the Drops told as ready could not be stored");
        }
    }
}
