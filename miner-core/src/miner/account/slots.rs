use super::*;

use crate::scheduler::QueueBlock;

impl<T: KickApi> AccountMiner<T> {
    // ! Marked claimed by the catalogue, by Kick's own answer (it may list an ended campaign for a
    // while), or by the journal once neither does.
    pub(super) fn claimed_rewards(&self) -> impl Iterator<Item = &str> {
        self.campaigns
            .values()
            .flat_map(|campaign| &campaign.drops)
            .filter(|drop| drop.claimed)
            .map(|drop| drop.id.as_str())
            .chain(
                self.progress
                    .values()
                    .filter(|read| read.claimed)
                    .map(|read| read.reward_id.as_str()),
            )
            .chain(self.drop_dates.keys().map(String::as_str))
    }

    // ! A channel turned off in the list is not a followed one either.
    fn followed_logins(&self) -> impl Iterator<Item = &str> {
        let off: HashSet<&str> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| !streamer.enabled)
            .map(|streamer| streamer.login.as_str())
            .collect();

        self.followed
            .iter()
            .map(String::as_str)
            .filter(move |login| !off.contains(login))
    }

    // ! A listed channel would start being watched for its points: a place is free.
    fn fills_a_place(&self, plan: &scheduler::Plan) -> bool {
        plan.slots.iter().any(|wanted| {
            matches!(wanted.purpose, SlotPurpose::Points { .. })
                && !self
                    .slots
                    .iter()
                    .any(|slot| slot.channel.id == wanted.channel.id)
        })
    }

    // ! Everything a plan of this account reads.
    fn farm_input<'a>(
        &'a self,
        balances: Option<&'a KeptBalances>,
        now: Timestamp,
    ) -> scheduler::FarmInput<'a> {
        scheduler::FarmInput::new(&self.settings, self.context.spread_rank)
            .with_balances(balances)
            .with_pauses(self.pauses(now))
            .with_own_channel(&self.own_channel)
            .with_followed(self.followed_logins())
            .with_claimed(self.claimed_rewards())
    }

    // ! The quiet hours to come, until the last campaign ends.
    pub(super) fn pauses(&self, now: Timestamp) -> miner_kit::pauses::Pauses {
        let last = self
            .campaigns
            .values()
            .map(|campaign| campaign.ends_at)
            .max();

        self.context
            .quiet_hours
            .borrow()
            .pauses(now, last.unwrap_or(now))
    }

    pub(super) async fn apply_plan(&mut self, now: Timestamp) {
        if !self.effectively_mining() {
            return;
        }

        setaside::expire(&mut self.set_aside, now);
        self.check_milestones(now);
        // ! A cooldown that ends while the channel watched instead is still earning minutes is kept:
        // the plan would otherwise leave a working channel for the higher-ranked one that never
        // credited.
        let crediting_campaign = self
            .drop_progress_at
            .filter(|at| now.duration_since(*at).as_mins() < i64::from(CHANNEL_STALL_MINUTES))
            .and_then(|_| self.active_drop_campaign());
        self.cooled_channels.retain(|(campaign_id, _), until| {
            *until > now || crediting_campaign.as_ref() == Some(campaign_id)
        });
        self.unwatchable.retain(|_, until| *until > now);
        self.end_channel_breaks(now);

        let aside = setaside::active(&self.set_aside, now);
        let retried: Vec<(String, String)> = self
            .campaigns
            .values()
            .filter(|campaign| {
                !aside.contains_key(&campaign.id)
                    && setaside::take_pending_retry(&mut self.set_aside, &campaign.id)
            })
            .map(|campaign| (campaign.id.clone(), campaign.name.clone()))
            .collect();

        for (campaign_id, campaign_name) in &retried {
            self.retry_campaign(campaign_id, campaign_name);
        }

        let live_by_campaign = self.live_by_campaign().await;
        self.rotate_stalled_channel(now, &live_by_campaign);

        for streamer in &self.settings.channel_points.streamers {
            self.streamer_points
                .entry(streamer.login.clone())
                .or_default();
        }

        let mut balances = std::mem::take(&mut self.balances);
        let mut plan = self.plan_for(&aside, &live_by_campaign, &mut balances, now);

        // ! Plans only tried: the balances they are ranked by are not kept.

        while self.end_needless_break(&plan, |miner| {
            miner.plan_for(&aside, &live_by_campaign, &mut balances.clone(), now)
        }) {
            plan = self.plan_for(&aside, &live_by_campaign, &mut balances, now);
        }

        self.balances = balances;

        for item in &mut plan.queue {
            if item.blocked == Some(scheduler::QueueBlock::SetAside) {
                item.set_aside_stall_minutes = Some(PROGRESS_STALL_MINUTES);
            }
        }

        self.tell_campaigns_unlinked(&plan.left_out);
        self.last_queue = std::mem::take(&mut plan.queue);
        self.last_left_out = std::mem::take(&mut plan.left_out);
        self.tell_points_paused(&plan.points_paused);
        self.tell_own_channel_skipped(plan.own_channel_skipped.take());

        let mut keep = Vec::new();
        let previous: Vec<ActiveSlot> = std::mem::take(&mut self.slots);
        // ! The idle slot is never in the plan: without this it was stopped
        // and restarted on every pass, reconnecting its socket every 20 s.
        let idle_wanted = scheduler::idle_wanted(&self.settings, &plan.slots);

        for mut slot in previous {
            let idle = slot.purpose.kind() == SlotPurposeKind::Idle;
            let wanted = (!idle)
                .then(|| {
                    plan.slots.iter().find(|wanted| {
                        wanted.channel.login == slot.channel.login
                            && slot.purpose.keeps_stream(&wanted.purpose)
                            && slot.matches_broadcast(&wanted.channel)
                    })
                })
                .flatten();
            let still_wanted = if idle {
                idle_wanted && self.still_live(&slot).await
            } else {
                wanted.is_some()
            };

            if still_wanted {
                // ! The next drop of the same campaign keeps the stream and its
                // socket: only the slot's purpose moves on.
                if let Some(wanted) = wanted {
                    let told = !slot.purpose.same_watch(&wanted.purpose);

                    slot.purpose = wanted.purpose.clone();

                    if told {
                        let event = self.watch_started_event(&slot.channel, &slot.purpose);

                        self.publish(event);
                    }
                }

                keep.push(slot);
            } else {
                let stop = self.stop_reason(&slot, &plan.slots, plan.switch);

                self.stop_slot(slot, stop).await;
            }
        }

        self.slots = keep;

        for wanted in &plan.slots {
            let already = self
                .slots
                .iter()
                .any(|slot| slot.channel.login == wanted.channel.login);

            if !already {
                self.start_slot(wanted.channel.clone(), wanted.purpose.clone())
                    .await;
            }
        }

        if idle_wanted {
            self.watch_for_xp().await;
        }

        let leavable = self.leavable(&plan, now, |miner| {
            miner.plan_for(&aside, &live_by_campaign, &mut miner.balances.clone(), now)
        });

        for slot in &mut self.slots {
            slot.replaceable =
                slot.purpose.kind() == SlotPurposeKind::Idle || leavable.contains(&slot.channel.id);
        }
    }

    fn plan_for(
        &self,
        aside: &HashMap<String, Timestamp>,
        live_by_campaign: &HashMap<String, Vec<Channel>>,
        balances: &mut KeptBalances,
        now: Timestamp,
    ) -> scheduler::Plan {
        let live = self.watchable_live(live_by_campaign);
        let empty = PointsState::default();
        let watchable = |channel: &Channel| {
            !self.unwatchable.contains_key(&channel.login) && !self.kept_off(&channel.id)
        };
        let followed: Vec<(&Channel, StreamerSettings)> = if self.follows_fallback() {
            self.followed_live
                .iter()
                .filter(|channel| watchable(channel))
                .map(|channel| (channel, StreamerSettings::new(&channel.login)))
                .collect()
        } else {
            Vec::new()
        };
        let streamers: Vec<StreamerState> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|settings| StreamerState {
                settings,
                tier: self.watch_tier(settings),
                channel: self
                    .channels_cache
                    .get(&settings.login)
                    .filter(|channel| watchable(channel)),
                points: self
                    .streamer_points
                    .get(&settings.login)
                    .expect("seeded above"),
                goal_pending: self.goal_pending(settings),
            })
            .chain(followed.iter().map(|(channel, settings)| StreamerState {
                settings,
                tier: WatchTier::Followed,
                channel: Some(*channel),
                points: &empty,
                goal_pending: false,
            }))
            .collect();

        let current_owned = self.active_drop_campaign().and_then(|campaign_id| {
            self.slots
                .iter()
                .find(|slot| matches!(&slot.purpose, SlotPurpose::Drop { campaign_id: id, .. } if *id == campaign_id))
                .map(|slot| (campaign_id, slot.channel.id.clone()))
        });
        let current =
            current_owned
                .as_ref()
                .map(|(campaign_id, channel_id)| scheduler::CurrentDrop {
                    campaign_id,
                    channel_id,
                });

        let campaigns = self.campaigns.values();
        let planned = |balances: Option<&KeptBalances>| {
            scheduler::plan(
                &self.farm_input(balances, now),
                campaigns.clone(),
                aside,
                &live,
                &streamers,
                current,
                now,
            )
        };
        let mut plan = if self.settings.channel_points.balance_priority {
            balances.plan(
                scheduler::live_balances(&streamers),
                |kept| planned(Some(kept)),
                |plan| self.fills_a_place(plan),
            )
        } else {
            *balances = KeptBalances::default();
            planned(None)
        };
        for item in &mut plan.queue {
            if item.blocked == Some(QueueBlock::NoLiveChannel)
                && self.only_excluded_live(&item.campaign_id, live_by_campaign)
            {
                item.blocked = Some(QueueBlock::ExcludedChannels);
            }
        }

        plan
    }

    // ! The one watched keeps its place until a better one is on, and is left only once that one is
    // watched.
    async fn watch_for_xp(&mut self) {
        let Some(watched) = self.slots.first().map(|slot| slot.channel.login.clone()) else {
            if let Some((channel, reason)) = self.idle_channel().await {
                self.start_slot(channel, SlotPurpose::Idle { reason }).await;
            }

            return;
        };
        let better = self.better_idle_channel(self.idle_reason(&watched)).await;

        // ! Told after the read of the follows, which may name the one watched.
        self.slots[0].purpose = SlotPurpose::Idle {
            reason: self.idle_reason(&watched),
        };

        let Some((next, reason)) = better.filter(|(next, _)| next.login != watched) else {
            return;
        };
        let name = next.display_name.clone();

        self.start_slot(next, SlotPurpose::Idle { reason }).await;

        if self.slots.len() > 1 {
            let left = self.slots.remove(0);
            let stop = Stop {
                next: Some(name),
                ..Stop::new(if reason == IdleReason::Listed {
                    StopReason::ListedLive
                } else {
                    StopReason::FollowedLive
                })
            };

            self.stop_slot(left, stop).await;
        }
    }

    // ! The idle stream is read on the channel reads' schedule, a failed read
    // keeping the last one: an unanswered question confirms nothing.
    async fn still_live(&mut self, slot: &ActiveSlot) -> bool {
        if self.unwatchable.contains_key(&slot.channel.login) || self.kept_off(&slot.channel.id) {
            return false;
        }

        let refused = |miner: &Self, channel: &Channel| {
            scheduler::idle_refused(
                &miner.settings,
                miner.campaigns.values(),
                channel,
                Timestamp::now(),
            )
        };

        if let Some(channel) = self.channels_cache.get(&slot.channel.login) {
            return channel.live && slot.matches_broadcast(channel) && !refused(self, channel);
        }

        let now = tokio::time::Instant::now();

        if self
            .idle_checked_at
            .is_some_and(|at| now.duration_since(at) < CHANNELS_INTERVAL)
        {
            return true;
        }

        match self.client.channel(&slot.channel.login).await {
            Ok(channel) => {
                let read = channels::to_domain_channel(&channel);

                self.idle_checked_at = Some(now);
                self.channel_known(&slot.channel.login);

                read.live && slot.matches_broadcast(&read) && !refused(self, &read)
            }
            Err(error) if error.not_found() => {
                self.idle_checked_at = Some(now);

                !self.channel_missing(&slot.channel.login)
            }
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %slot.channel.login, %error, "idle stream lookup failed");

                true
            }
        }
    }

    // ! The planned stream is read once more before its socket opens: a stream
    // that ended or left the campaign's category since the list was read is
    // remembered as such, so the next plan picks another one.
    fn refuses(&self, read: &Channel, purpose: &SlotPurpose, now: Timestamp) -> bool {
        !read.live
            || match purpose {
                SlotPurpose::Drop { campaign_id, .. } => self
                    .campaigns
                    .get(campaign_id)
                    .is_some_and(|campaign| !scheduler::streams_for(campaign, read)),
                SlotPurpose::Idle { .. } => {
                    scheduler::idle_refused(&self.settings, self.campaigns.values(), read, now)
                }
                SlotPurpose::Points { .. } => {
                    scheduler::points_refused(&self.settings, self.campaigns.values(), read, now)
                }
            }
    }

    pub(super) async fn start_slot(&mut self, channel: Channel, purpose: SlotPurpose) {
        // ! Never a watch on a session Kick refused: `LoginRequired` holds no slot.
        if self.status == AccountStatus::LoginRequired {
            return;
        }

        let resolved = match self.client.channel(&channel.login).await {
            Ok(resolved) => resolved,
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %channel.login, %error, "channel resolve failed before watching");

                return;
            }
        };
        let read = channels::to_domain_channel(&resolved);
        let now = Timestamp::now();

        if self.refuses(&read, &purpose, now) {
            if let Some(cached) = self.channels_cache.get_mut(&read.login) {
                *cached = read;
            }

            self.refused_reads
                .insert(channel.login, self.context.clock.corrected_now());

            return;
        }

        let Some(livestream) = resolved.livestream.filter(|live| live.is_live) else {
            return;
        };

        self.refused_reads.remove(&channel.login);

        if purpose.kind() == SlotPurposeKind::Idle {
            self.idle_checked_at = Some(tokio::time::Instant::now());
        }

        // ! A fresh Drop watch starts its own stall clock: nothing credited
        // yet is not the same as nothing credited for `CHANNEL_STALL_MINUTES`.
        if matches!(purpose, SlotPurpose::Drop { .. }) {
            self.drop_credit_at = now;
        }

        // ! The fresh read, not the plan's copy: its category is the one the
        // checks above just passed.
        let mut channel = read;

        channel.broadcast_id = Some(livestream.id.to_string());

        // ! The account's own: removing or locking it stops the socket too,
        // whatever the slot's own bookkeeping was doing then.
        let cancel = self.cancel.child_token();

        self.client.start_viewer_socket(
            resolved.id,
            resolved.slug,
            livestream.id,
            self.context.watch_intervals.clone(),
            cancel.clone(),
            self.viewer_events_tx.clone(),
        );

        let event = self.watch_started_event(&channel, &purpose);

        self.publish(event);

        self.slots.push(ActiveSlot {
            channel,
            purpose,
            since: Timestamp::now(),
            channel_id: resolved.id,
            cancel,
            socket_failures: 0,
            no_live_since: None,
            unshared_seconds: 0,
            replaceable: false,
        });
    }

    // ! Why a watched stream stops, as far as the plan and this account's own
    // reads tell: a Drops watch only moves for its stream ending, leaving the
    // campaign's category, or a live channel of the streamer list.
    fn stop_reason(
        &self,
        slot: &ActiveSlot,
        wanted: &[scheduler::Slot],
        switch: Option<scheduler::ChannelSwitch>,
    ) -> Stop {
        if let Some(reason) = self.left_by_choice(&slot.channel.id) {
            return Stop::new(reason);
        }

        if self.unwatchable.contains_key(&slot.channel.login) {
            return Stop::new(StopReason::NothingToWatch);
        }

        if let Some(paused) = self
            .points_paused
            .iter()
            .find(|p| p.login == slot.channel.login)
        {
            return Stop::new(match paused.pause {
                PointsPause::DropsSession => StopReason::PointsDropsSession,
                PointsPause::Excluded => StopReason::PointsExcluded,
                PointsPause::OwnChannel | PointsPause::PointsOff => StopReason::PlanChanged,
            });
        }

        let SlotPurpose::Drop { campaign_id, .. } = &slot.purpose else {
            return Stop::new(StopReason::PlanChanged);
        };
        let next = wanted.iter().find_map(|wanted| match &wanted.purpose {
            SlotPurpose::Drop {
                campaign_id: id, ..
            } => Some((id, &wanted.channel)),
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        });

        match next {
            Some((id, next)) if id == campaign_id => {
                let read = self.channels_cache.get(&slot.channel.login).or(self
                    .drops_watch_read
                    .as_ref()
                    .filter(|read| read.login == slot.channel.login));

                match (switch, read) {
                    (Some(scheduler::ChannelSwitch::Listed), _) => Stop {
                        next: Some(next.display_name.clone()),
                        ..Stop::new(StopReason::ListedLive)
                    },
                    (Some(scheduler::ChannelSwitch::Followed), _) => Stop {
                        next: Some(next.display_name.clone()),
                        ..Stop::new(StopReason::FollowedLive)
                    },
                    (_, Some(read)) if !read.live => Stop::new(StopReason::StreamEnded),
                    (_, Some(read)) if !slot.matches_broadcast(read) => {
                        Stop::new(StopReason::StreamRestarted)
                    }
                    (_, Some(_)) => Stop::new(StopReason::LeftCategory),
                    (_, None) => Stop::new(StopReason::LeftLiveChannels),
                }
            }
            Some((id, _)) => Stop {
                next: Some(
                    self.campaigns
                        .get(id)
                        .map_or_else(|| id.clone(), |campaign| campaign.name.clone()),
                ),
                ..Stop::new(StopReason::ComesFirst)
            },
            None => match self
                .last_queue
                .iter()
                .find(|item| &item.campaign_id == campaign_id)
            {
                None => Stop::new(StopReason::LeftOrder),
                Some(item) if item.blocked == Some(scheduler::QueueBlock::SetAside) => {
                    Stop::new(StopReason::SetAside)
                }
                Some(_) => Stop::new(StopReason::NoLiveChannel),
            },
        }
    }

    async fn stop_slot(&mut self, slot: ActiveSlot, stop: Stop) {
        slot.cancel.cancel();

        let detail = stop
            .reason
            .describe(stop.next.as_deref().unwrap_or_default());
        let campaign_id = match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.clone()),
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        };
        let event = self
            .emit(
                EventKind::WatchStopped,
                format!("Stopped watching {}", slot.channel.display_name),
            )
            .context(EventContext {
                miner: Some(miner_of(&slot.purpose)),
                campaign_id,
                stop_reason: Some(stop.reason),
                next: stop.next,
                ..EventContext::channel(slot.channel.login.clone())
            })
            .detail(detail);

        self.publish(event);
    }

    pub(super) async fn stop_all_slots(&mut self, reason: StopReason) {
        let slots = std::mem::take(&mut self.slots);

        for slot in slots {
            self.stop_slot(slot, Stop::new(reason)).await;
        }
    }

    pub(super) fn watch_started_event(
        &mut self,
        channel: &Channel,
        purpose: &SlotPurpose,
    ) -> MinerEvent {
        let title = match purpose {
            SlotPurpose::Drop { .. } => format!("Watching {} for Drops", channel.display_name),
            SlotPurpose::Points { .. } => format!("Watching {} for points", channel.display_name),
            SlotPurpose::Idle { .. } => format!("Watching {} for XP", channel.display_name),
        };
        let (watch_reason, idle_reason, campaign_id) = match purpose {
            SlotPurpose::Points { reason } => (Some(*reason), None, None),
            SlotPurpose::Drop { campaign_id, .. } => {
                self.campaign_channels
                    .insert(campaign_id.clone(), channel.login.clone());

                (None, None, Some(campaign_id.clone()))
            }
            SlotPurpose::Idle { reason } => (None, Some(*reason), None),
        };

        self.emit(EventKind::WatchStarted, title)
            .context(EventContext {
                miner: Some(miner_of(purpose)),
                watch_reason,
                idle_reason,
                campaign_id,
                ..EventContext::channel(channel.login.clone())
            })
    }

    fn tell_points_paused(&mut self, paused: &[PausedStreamer]) {
        let fresh: Vec<PausedStreamer> = paused
            .iter()
            .filter(|item| !self.points_paused.contains(item))
            .cloned()
            .collect();

        self.points_paused = paused.to_vec();

        for item in fresh {
            self.tell_points_pause(item);
        }
    }

    fn tell_own_channel_skipped(&mut self, skipped: Option<String>) {
        let Some(login) = skipped.filter(|_| !self.own_channel_told) else {
            return;
        };

        self.own_channel_told = true;
        self.tell_points_pause(PausedStreamer {
            login,
            campaign_id: None,
            pause: PointsPause::OwnChannel,
            excluded_by: None,
            matched: None,
        });
    }

    fn tell_points_pause(&mut self, paused: PausedStreamer) {
        let PausedStreamer {
            login,
            campaign_id,
            pause,
            excluded_by,
            matched,
        } = paused;
        let name = campaign_id
            .as_ref()
            .and_then(|id| self.campaigns.get(id))
            .map(|c| c.name.clone())
            .unwrap_or_default();

        tracing::info!(
            account = %self.login,
            channel = %login,
            campaign_id,
            "points channel paused: {}",
            pause.describe(),
        );

        let list = excluded_by.map(|by| by.list);
        let (category, word) = match list {
            Some(ExclusionList::Category) => (matched.clone(), None),
            Some(ExclusionList::Word) => (None, matched.clone()),
            _ => (None, None),
        };
        let matched = matched.unwrap_or_default();
        let text = match (pause, list) {
            (PointsPause::DropsSession, _) => format!(
                "Channel points paused on {login} while {name} is farmed: Kick credits a Drop only on a channel watched alone"
            ),
            (PointsPause::Excluded, Some(ExclusionList::Category)) => format!(
                "Channel points paused on {login}: it streams {matched}, which this account excludes from channel points"
            ),
            (PointsPause::Excluded, Some(ExclusionList::Word)) => format!(
                "Channel points paused on {login}: its live title holds \"{matched}\", which this account excludes from channel points"
            ),
            (PointsPause::Excluded, _) => format!(
                "Channel points paused on {login}: it streams {name}, which this account ignores for channel points"
            ),
            (PointsPause::PointsOff, _) => format!(
                "Channel points paused on {login}: the channel turned them off, it is watched again once they are back"
            ),
            (PointsPause::OwnChannel, _) => format!(
                "{login} is never farmed: it is this account's own channel, where Kick credits neither channel points nor Drops"
            ),
        };
        let event = self.emit(EventKind::Info, text).context(EventContext {
            points_pause: Some(pause),
            excluded_by,
            category,
            word,
            campaign_id,
            ..EventContext::channel(login)
        });

        self.publish(event);
    }

    // ! Silent: the account only ever hears about a stalled campaign once,
    // when it first gets set aside (`set_aside_campaign`); the retries that
    // follow, successful or not, stay in the journal only.
    fn retry_campaign(&mut self, campaign_id: &str, campaign_name: &str) {
        let event = self
            .emit(
                EventKind::CampaignRetried,
                format!("Retrying {campaign_name}"),
            )
            .context(EventContext::campaign(campaign_id.to_owned()))
            .silent();

        self.publish(event);
    }

    // ! `notify`: false past the stall's first notification, while its own
    // retry delay keeps doubling (`setaside::observe`); still journaled.
    pub(super) fn set_aside_campaign(
        &mut self,
        campaign_id: &str,
        drop_id: &str,
        retry_at: Timestamp,
        first: bool,
        notify: bool,
    ) {
        let name = self
            .campaigns
            .get(campaign_id)
            .map(|campaign| campaign.name.clone())
            .unwrap_or_default();
        // ! The first time names watching the Drop's stream elsewhere as the
        // likely cause, since Kick never confirms it the way Twitch's drop
        // session answer does; every one after that is a plain stall.
        let hint = if first {
            " (you may be watching this Drop's stream yourself, elsewhere)"
        } else {
            ""
        };
        let mut event = self
            .emit(
                EventKind::CampaignSetAside,
                format!(
                    "{name} is set aside: no progress in {PROGRESS_STALL_MINUTES} minutes{hint}, retrying at {} UTC",
                    retry_at.strftime("%Y-%m-%d %H:%M"),
                ),
            )
            .context(EventContext {
                required: Some(PROGRESS_STALL_MINUTES),
                set_aside_until: Some(retry_at),
                maybe_elsewhere: first,
                ..EventContext::drop(campaign_id, drop_id)
            });

        if !notify {
            event = event.silent();
        }

        self.publish(event);
    }

    pub(super) async fn handle_viewer_event(&mut self, channel_id: u64, event: ViewerEvent) {
        let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.channel_id == channel_id)
        else {
            return;
        };

        match event {
            // ! Only watch time Kick counts ends the problem: a connection that opens, then drops each
            // time, counts none.
            ViewerEvent::TrackingSent(credited) => {
                self.slots[index].socket_failures = 0;
                self.slots[index].no_live_since = None;

                if self
                    .slots
                    .iter()
                    .all(|slot| slot.socket_failures < WATCH_SOCKET_FAILURES_MAX)
                {
                    self.watch_socket_problem = None;
                    self.watch_socket_told = None;
                }

                self.count_watched(credited);

                if let SlotPurpose::Drop { campaign_id, .. } = &self.slots[index].purpose {
                    setaside::record_watch(&mut self.set_aside, campaign_id, credited);
                }

                self.share_watch(index, credited);
            }
            ViewerEvent::Unread(error) => {
                if self.socket_failures_last(index, &error.to_string()) {
                    self.watch_unread(&error).await;
                }
            }
            // ! No failure of Kick's while its stream can just have ended: the next channels read
            // ends that watch. One that still says it live makes it an answer that cannot be used.
            ViewerEvent::NoLive => {
                let since = *self.slots[index]
                    .no_live_since
                    .get_or_insert_with(tokio::time::Instant::now);

                if since.elapsed() >= UNWATCHABLE_AFTER {
                    self.leave_unwatchable(index);

                    return;
                }

                let error = Error::InvalidResponse("no live named".into());

                if self.socket_failures_last(index, &error.to_string())
                    && self.channels_at.is_some_and(|at| at > since)
                {
                    self.watch_unread(&error).await;
                }
            }
            ViewerEvent::Failed(error) => {
                self.slots[index].no_live_since = None;
                self.socket_failed(index, ErrorCode::WatchSocketUnreachable, &error.to_string());
            }
            ViewerEvent::Blocked(address) => {
                self.slots[index].no_live_since = None;

                let cause = format!("{} answers {address}", WatchSocketHost::Websockets.name());

                self.socket_failed(index, ErrorCode::WatchSocketBlocked, &cause);
            }
        }
    }

    // ! Kick says the channel live on one address and names no live on the one a watch needs, as for
    // a stream blocked in the viewer's country: nothing is ever credited there. The next plan takes
    // another channel, and this one is tried again after the cooldown.
    fn leave_unwatchable(&mut self, index: usize) {
        let slot = &self.slots[index];
        let channel = &slot.channel;
        let until = Timestamp::now() + CHANNEL_COOLDOWN;

        tracing::info!(
            account = %self.login,
            channel = %channel.display_name,
            "Leaving a channel said live without a live to watch",
        );
        if let SlotPurpose::Drop { campaign_id, .. } = &slot.purpose {
            self.cooled_channels
                .insert((campaign_id.clone(), channel.id.clone()), until);
        }
        self.unwatchable.insert(channel.login.clone(), until);
        // ! The live followed channels were read only until the slots could be filled.
        self.followed_live_at = None;
        self.watch_socket_problem = None;
    }

    // ! Shown while it lasts and told nowhere, as any read that keeps failing.
    async fn watch_unread(&mut self, error: &Error) {
        self.ask_sign_in_host(error).await;

        let code = retried(error).unwrap_or(ErrorCode::KickRejected);

        self.watch_socket_problem = Some(code);
        self.problem = Some(self.named(code));
        self.push_snapshot();
    }

    fn count_watched(&mut self, credited: Duration) {
        self.watched_seconds += credited.as_secs();
        self.stats.minutes_watched = self
            .stats
            .minutes_watched
            .saturating_add(self.watched_seconds / 60);
        self.watched_seconds %= 60;
    }

    fn socket_failed(&mut self, index: usize, code: ErrorCode, cause: &str) {
        if self.socket_failures_last(index, cause) {
            let login = self.slots[index].channel.login.clone();

            self.watch_socket_failed(code, cause, login);
        }
    }

    // ! One more: true once they are no passing hiccup.
    fn socket_failures_last(&mut self, index: usize, cause: &str) -> bool {
        let slot = &mut self.slots[index];

        slot.socket_failures = slot.socket_failures.saturating_add(1);

        tracing::debug!(account = %self.login, channel = %slot.channel.login, failures = slot.socket_failures, cause, "viewer socket failed");

        slot.socket_failures >= WATCH_SOCKET_FAILURES_MAX
    }

    // ! Nothing is credited while no viewer socket holds, Drops included:
    // the account shows it, and the Journal tells it once per episode.
    fn watch_socket_failed(&mut self, code: ErrorCode, cause: &str, login: String) {
        let shown = self.watch_socket_problem.replace(code) == Some(code);

        if self.watch_socket_told == Some(code) {
            if !shown {
                self.problem = Some(code);
                self.push_snapshot();
            }

            return;
        }

        self.watch_socket_told = Some(code);
        self.problem = Some(code);

        let host = WatchSocketHost::Websockets.name();

        tracing::warn!(account = %self.login, channel = %login, cause, "{host} cannot be reached: nothing is credited until it can");

        let event = self
            .emit(
                EventKind::Error,
                format!("{host} cannot be reached ({cause}): nothing is credited until it can"),
            )
            .context(EventContext {
                problem: Some(code),
                ..EventContext::channel(login)
            });

        self.publish(event);
        self.push_snapshot();
    }

    // ! Checked once a plan pass, with a fresh live list: a classic Drops watch
    // with no credited progress for `CHANNEL_STALL_MINUTES` gives way to
    // another live channel of the campaign, kept out for the cooldown. The
    // campaign itself is only set aside at `PROGRESS_STALL_MINUTES`, after
    // every live channel had its turn, like Twitch.
    fn rotate_stalled_channel(
        &mut self,
        now: Timestamp,
        live_by_campaign: &HashMap<String, Vec<Channel>>,
    ) -> bool {
        let stalled = now.duration_since(self.drop_credit_at).as_mins();

        if stalled < i64::from(CHANNEL_STALL_MINUTES) {
            return false;
        }

        let Some((campaign_id, channel)) = self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => {
                Some((campaign_id.clone(), slot.channel.clone()))
            }
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        }) else {
            return false;
        };
        let Some(campaign) = self.campaigns.get(&campaign_id) else {
            return false;
        };
        let another = live_by_campaign.get(&campaign_id).is_some_and(|list| {
            list.iter().any(|other| {
                other.id != channel.id
                    && other.live
                    && !self.kept_off(&other.id)
                    && scheduler::streams_for(campaign, other)
                    && !self.set_aside_for(&campaign_id, other)
            })
        });

        if !another {
            return false;
        }

        tracing::info!(
            account = %self.login,
            channel = %channel.display_name,
            campaign = %campaign.name,
            minutes = stalled,
            "Rotating off a channel that credits no Drops minutes",
        );
        self.cooled_channels
            .insert((campaign_id, channel.id), now + CHANNEL_COOLDOWN);
        self.drop_credit_at = now;

        true
    }
}

pub(super) struct Stop {
    reason: StopReason,
    next: Option<String>,
}

impl Stop {
    fn new(reason: StopReason) -> Self {
        Self { reason, next: None }
    }
}
