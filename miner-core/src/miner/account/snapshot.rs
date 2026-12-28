use super::*;
use crate::api::{CampaignProgress, DropProgressView, DropState};

impl<T: KickApi> AccountMiner<T> {
    // ! What the account shows: a problem that stops it or that it tells by itself once it is sure,
    // else a read that keeps failing. A failure the next pass clears is for the logs alone.
    fn shown_problem(&self) -> (Option<ErrorCode>, Option<FailingRead>) {
        if !self.effectively_mining() || self.problem.is_some_and(ErrorCode::stops_account) {
            return (self.problem, None);
        }

        let now = tokio::time::Instant::now();

        [
            (AccountRead::Session, &self.session_retry),
            (AccountRead::Inventory, &self.progress_retry),
            (AccountRead::Channels, &self.channels_retry),
        ]
        .into_iter()
        .find_map(|(read, retry)| retry.lasting(read, now))
        .map(|(code, failing)| {
            // ! Refused as an ended session would be, the sign-in being checked and good.
            (code.unwrap_or(ErrorCode::KickRejected), Some(failing))
        })
        .or(self.watch_socket_problem.map(|code| (code, None)))
        .map_or((None, None), |(code, failing)| {
            (Some(self.named(code)), failing)
        })
    }

    // ! Every known campaign is sent as its own account-specific state
    // (`progress`): a simpler, slightly heavier contract than diffing
    // against the shared catalogue copy, traded for not having to keep a
    // second "catalogue as last sent" snapshot around per account.
    pub(super) fn push_snapshot(&mut self) {
        let mut settings = self.settings.clone();

        settings.turn_on(&self.excluded_on);

        let mut slots: Vec<SlotView> = self.slots.iter().map(|slot| self.slot_view(slot)).collect();
        let mut streamers: Vec<StreamerView> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|streamer| {
                let channel = self.channels_cache.get(&streamer.login).cloned();
                let points = self
                    .streamer_points
                    .get(&streamer.login)
                    .cloned()
                    .unwrap_or_default();
                let watching = self
                    .slots
                    .iter()
                    .any(|slot| slot.channel.login == streamer.login);
                let paused = self
                    .points_paused
                    .iter()
                    .find(|paused| paused.login == streamer.login);
                let excluded = self.settings.exclusions.excludes_channel(&streamer.login);

                StreamerView {
                    login: streamer.login.clone(),
                    channel,
                    points,
                    watching,
                    paused: if streamer.login.eq_ignore_ascii_case(&self.own_channel) {
                        Some(PointsPause::OwnChannel)
                    } else if excluded {
                        Some(PointsPause::Excluded)
                    } else {
                        paused.map(|paused| paused.pause)
                    },
                    paused_by: if excluded {
                        Some(ExcludedBy {
                            list: ExclusionList::Channel,
                            side: ExclusionSide::ChannelPoints,
                        })
                    } else {
                        paused.and_then(|paused| paused.excluded_by)
                    },
                    goal_pending: self.goal_pending(streamer),
                    bet_loss: self.bet_loss(streamer),
                    virtual_results: self
                        .virtual_results
                        .get(&streamer.login)
                        .cloned()
                        .unwrap_or_default(),
                    milestones_reached: streamer
                        .milestones
                        .iter()
                        .filter_map(|milestone| self.reached(&streamer.login, milestone).copied())
                        .collect(),
                }
            })
            .collect();

        self.context.box_arts.fill(
            streamers
                .iter_mut()
                .filter_map(|view| view.channel.as_mut())
                .chain(slots.iter_mut().map(|slot| &mut slot.channel)),
        );

        let progress: Vec<CampaignProgress> = self
            .campaigns
            .values()
            .map(|campaign| CampaignProgress {
                id: campaign.id.clone(),
                linked: campaign.linked,
                connect_url: campaign.connect_url.clone(),
                in_inventory: campaign.in_inventory,
                drops: campaign
                    .drops
                    .iter()
                    .map(|drop| DropState {
                        id: drop.id.clone(),
                        current_minutes: drop.current_minutes,
                        instance_id: drop.instance_id.clone(),
                        claimed: drop.claimed,
                        claimable: drop.claimable,
                        preconditions_met: drop.preconditions_met,
                    })
                    .collect(),
            })
            .collect();

        let (problem, failing_read) = self.shown_problem();
        let snapshot = AccountSnapshot {
            id: self.id.clone(),
            login: self.login.clone(),
            own_channel: Some(self.own_channel.clone()),
            display_name: self.display_name.clone(),
            nickname: None,
            chosen_avatar: None,
            source: self.source,
            avatar_url: self.avatar_url.clone(),
            settings,
            status: self.status,
            problem,
            failing_read,
            state: self.status.state(problem),
            capacity: scheduler::capacity(
                &self.settings,
                self.slots.iter().map(|slot| &slot.purpose),
            ),
            slots,
            queue: self.last_queue.clone(),
            left_out: self.last_left_out.clone(),
            streamers,
            progress,
            other_campaigns: Vec::new(),
            refused_claims: self.claims.refused_drops(),
            drop_dates: self.drop_dates.clone(),
            gamification: self.gamification.clone(),
            inventory_read_at: self.progress_read_at,
            next_inventory_refresh_at: self.next_inventory_refresh_at(),
            stats: self.stats.clone(),
            updated_at: Timestamp::now(),
            // ! Overwritten centrally by `Manager::snapshot`: the account's own task never
            // talks to the site account directly.
            duplicate_elsewhere: false,
            farm_rows_set_aside: Vec::new(),
            pinned_rules: None,
            follow_sync: Default::default(),
        };

        publish_changed(&self.snapshot, snapshot);
        self.push_sheet();
    }

    fn slot_view(&self, slot: &ActiveSlot) -> SlotView {
        let drop = match &slot.purpose {
            SlotPurpose::Drop {
                campaign_id,
                drop_id,
            } => self.campaigns.get(campaign_id).and_then(|campaign| {
                campaign
                    .drops
                    .iter()
                    .find(|drop| &drop.id == drop_id)
                    .map(|drop| DropProgressView {
                        campaign_id: campaign_id.clone(),
                        campaign_name: campaign.name.clone(),
                        category: campaign.category.name.clone(),
                        drop_id: drop_id.clone(),
                        drop_name: drop.name.clone(),
                        current_minutes: drop.current_minutes,
                        required_minutes: drop.required_minutes,
                        image_url: drop.benefits.first().and_then(|b| b.image_url.clone()),
                    })
            }),
            _ => None,
        };

        let points = match &slot.purpose {
            SlotPurpose::Points { .. } => self.streamer_points.get(&slot.channel.login).cloned(),
            _ => None,
        };

        SlotView {
            channel: slot.channel.clone(),
            purpose: slot.purpose.clone(),
            miner: miner_of(&slot.purpose),
            since: slot.since,
            drop,
            points,
            replaceable: slot.replaceable,
            channel_id: slot.channel_id,
        }
    }
}

// ! Every pass rebuilds the snapshot: only one that differs in more than its time reaches the
// dashboards, so a paused or idle account sends nothing.
pub(super) fn publish_changed(
    sender: &watch::Sender<AccountSnapshot>,
    mut snapshot: AccountSnapshot,
) {
    sender.send_if_modified(|current| {
        let updated_at = snapshot.updated_at;

        snapshot.updated_at = current.updated_at;

        if *current == snapshot {
            return false;
        }

        snapshot.updated_at = updated_at;
        *current = snapshot;

        true
    });
}
