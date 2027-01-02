use super::*;
use miner_kit::feed::refresh_interval;

pub(super) fn to_domain_category(
    category: &crate::kick::types::Category,
) -> crate::domain::Category {
    crate::domain::Category {
        id: category.id.clone(),
        name: category.name.clone(),
        slug: category.slug.clone(),
        box_art_url: category.art_url.clone(),
    }
}

pub(super) fn to_domain_channel(channel: &crate::kick::channels::Channel) -> Channel {
    Channel {
        id: channel.slug.clone(),
        login: channel.slug.clone(),
        display_name: channel.username.clone(),
        avatar_url: channel.avatar_url.clone(),
        live: channel.livestream.as_ref().is_some_and(|l| l.is_live),
        broadcast_id: channel.livestream.as_ref().map(|l| l.id.to_string()),
        viewers: channel.livestream.as_ref().map(|l| u64::from(l.viewers)),
        category: channel
            .livestream
            .as_ref()
            .and_then(|l| l.category.as_ref())
            .map(to_domain_category),
        title: channel.livestream.as_ref().and_then(|l| l.title.clone()),
    }
}

impl<T: KickApi> AccountMiner<T> {
    pub(super) async fn refresh_channels(&mut self) -> Result<()> {
        let logins: Vec<String> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| streamer.enabled)
            .map(|streamer| streamer.login.clone())
            .collect();

        for login in &logins {
            match self.client.channel(login).await {
                Ok(channel) => {
                    let domain = to_domain_channel(&channel);
                    let live = domain.live;
                    let was_live = self
                        .channels_cache
                        .get(login)
                        .is_some_and(|channel| channel.live);
                    let display_name = domain.display_name.clone();

                    if live != was_live && self.channels_cache.contains_key(login) {
                        let kind = if live {
                            EventKind::StreamOnline
                        } else {
                            EventKind::StreamOffline
                        };
                        let title = format!(
                            "{display_name} is {}",
                            if live { "live" } else { "offline" }
                        );
                        let event = self
                            .emit(kind, title)
                            .context(EventContext::channel(login.clone()));

                        self.publish(event);
                    }

                    self.channel_known(login);
                    self.channels_cache.insert(login.clone(), domain);
                    self.chatroom_ids.insert(login.clone(), channel.chatroom_id);
                    self.channel_ids.insert(login.clone(), channel.id);
                }
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) if error.not_found() => {
                    if self.channel_missing(login) {
                        self.channel_gone(login);
                    }
                }
                Err(error) => {
                    tracing::debug!(account = %self.login, channel = %login, %error, "channel lookup failed");
                }
            }
        }

        self.channels_cache
            .retain(|login, _| logins.contains(login));
        self.chatroom_ids.retain(|login, _| logins.contains(login));
        self.points_off.retain(|login| logins.contains(login));

        let followed = &self.followed;

        self.points_refusals
            .retain(|login, _| logins.contains(login) || followed.contains(login));
        self.forget_unlisted_gone(&logins);
        self.channel_ids.retain(|login, _| logins.contains(login));

        self.read_drops_watch(&logins).await?;
        self.read_category_live().await
    }

    // ! The first campaign of the mining order waiting for a live channel the
    // catalogue has no fresh list for: one lookup of its category on Kick,
    // then of its own channels when it allows only some, kept as long as a
    // catalogue list is trusted.
    async fn read_category_live(&mut self) -> Result<()> {
        // ! Every read time aged here is on the servers' clock: the
        // catalogue's own, and this account's reads stamped to match.
        let now = self.context.clock.corrected_now();
        let max_age =
            drops_api::live_channels_max_age(refresh_interval(&*self.context.catalog.read().await));
        let fresh = |read_at: Timestamp| now.duration_since(read_at) < max_age;

        self.category_reads.retain(|_, entry| fresh(entry.read_at));
        self.refused_reads.retain(|_, at| fresh(*at));

        if self.has_drop_slot() {
            return Ok(());
        }

        let target = {
            let catalog = self.context.catalog.read().await;

            self.last_queue
                .iter()
                .filter(|item| {
                    matches!(
                        item.blocked,
                        Some(
                            scheduler::QueueBlock::NoLiveChannel
                                | scheduler::QueueBlock::ExcludedChannels
                        )
                    )
                })
                .filter(|item| !self.category_reads.contains_key(&item.campaign_id))
                .find(|item| {
                    !catalog
                        .live_channels
                        .get(&item.campaign_id)
                        .is_some_and(|entry| fresh(entry.read_at))
                })
                .and_then(|item| self.campaigns.get(&item.campaign_id))
                .cloned()
        };
        let Some(campaign) = target else {
            return Ok(());
        };
        let category = &campaign.category;

        match self
            .client
            .category_livestreams(Some(&category.id), LIVE_LOOKUP_LIMIT)
            .await
        {
            Ok(found) => {
                let mut channels: Vec<Channel> = found
                    .into_iter()
                    .map(|live| {
                        let mut channel = live_channel(live);

                        channel.category.get_or_insert_with(|| category.clone());

                        channel
                    })
                    .filter(|channel| scheduler::streams_for(&campaign, channel))
                    .collect();

                if !channels
                    .iter()
                    .any(|channel| self.serves(&campaign, channel))
                {
                    channels.extend(self.live_allowed_channel(&campaign).await?);
                }

                self.category_reads.insert(
                    campaign.id,
                    drops_api::CampaignChannels {
                        read_at: now,
                        channels,
                    },
                );
            }
            Err(Error::Unauthorized) => return Err(Error::Unauthorized),
            Err(error) => {
                tracing::debug!(account = %self.login, category = %category.name, %error, "category live channels lookup failed");
            }
        }

        Ok(())
    }

    fn serves(&self, campaign: &Campaign, channel: &Channel) -> bool {
        channel.live
            && scheduler::streams_for(campaign, channel)
            && !channel.id.eq_ignore_ascii_case(&self.own_channel)
            && !self.unwatchable.contains_key(&channel.login)
            && !self.kept_off(&channel.id)
            && !self
                .cooled_channels
                .contains_key(&(campaign.id.clone(), channel.id.clone()))
    }

    // ! A campaign kept to a few channels, none of them among the most viewed of its category:
    // Kick has no batch read, so they are read one by one until one is live for it. Each lookup
    // goes on from the last channel read, so a long list is covered by the next ones.
    async fn live_allowed_channel(&mut self, campaign: &Campaign) -> Result<Option<Channel>> {
        let allowed = &campaign.allowed_channels;
        let from = self
            .allowed_reads
            .get(&campaign.id)
            .copied()
            .unwrap_or_default();

        for index in (from..from + allowed.len().min(ALLOWED_READS_MAX)).map(|i| i % allowed.len())
        {
            let login = &allowed[index];

            self.allowed_reads.insert(campaign.id.clone(), index + 1);

            match self.client.channel(login).await {
                Ok(read) => {
                    let channel = to_domain_channel(&read);

                    if self.serves(campaign, &channel) {
                        return Ok(Some(channel));
                    }
                }
                Err(Error::Unauthorized) => return Err(Error::Unauthorized),
                Err(error) => {
                    tracing::debug!(account = %self.login, channel = %login, %error, "allowed channel lookup failed");
                }
            }
        }

        Ok(None)
    }

    // ! A listed streamer is read above already; any other stream the Drops
    // slot watches is read here, on the same schedule. A failed read keeps the
    // last one: an unanswered question confirms nothing. A channel Kick says
    // twice it does not know streams no more.
    async fn read_drops_watch(&mut self, listed: &[String]) -> Result<()> {
        let Some(login) = self
            .drops_watch()
            .map(|(_, channel)| channel.login.clone())
            .filter(|login| !listed.contains(login))
        else {
            self.drops_watch_read = None;

            return Ok(());
        };

        if self
            .drops_watch_read
            .as_ref()
            .is_some_and(|read| read.login != login)
        {
            self.drops_watch_read = None;
        }

        match self.client.channel(&login).await {
            Ok(channel) => {
                self.channel_known(&login);
                self.drops_watch_read = Some(to_domain_channel(&channel));
            }
            Err(Error::Unauthorized) => return Err(Error::Unauthorized),
            Err(error) if error.not_found() => {
                if self.channel_missing(&login) {
                    self.drops_watch_read = self.drops_watch().map(|(_, channel)| Channel {
                        live: false,
                        ..channel.clone()
                    });
                    self.refused_reads
                        .insert(login, self.context.clock.corrected_now());
                }
            }
            Err(error) => {
                tracing::debug!(account = %self.login, channel = %login, %error, "watched stream lookup failed");
            }
        }

        Ok(())
    }

    fn drops_watch(&self) -> Option<(&str, &Channel)> {
        self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => Some((campaign_id.as_str(), &slot.channel)),
            SlotPurpose::Points { .. } | SlotPurpose::Idle { .. } => None,
        })
    }

    // ! The catalogue's own `liveChannels`, refreshed every 5 min, or this
    // account's own category read when it has no fresh one, with this
    // account's own reads on top: a listed streamer's or the Drops watch's
    // read replaces its catalogue copy, adds it when it streams the
    // campaign's category, and drops it when it does not; a stream refused by
    // a later read is left out. The watched stream with no own read yet
    // stays: a catalogue read leaving it out is no proof it ended.
    pub(super) async fn live_by_campaign(&self) -> HashMap<String, Vec<Channel>> {
        let catalog = self.context.catalog.read().await;
        let now = self.context.clock.corrected_now();
        let max_age = drops_api::live_channels_max_age(refresh_interval(&*catalog));
        let lists = self.category_reads.iter().chain(
            catalog
                .live_channels
                .iter()
                .filter(|(_, entry)| now.duration_since(entry.read_at) < max_age),
        );
        let mut live: HashMap<String, Vec<Channel>> = HashMap::new();

        for (id, entry) in lists {
            let refused = |channel: &Channel| {
                self.refused_reads
                    .get(&channel.login)
                    .is_some_and(|at| *at >= entry.read_at)
            };

            live.insert(
                id.clone(),
                entry
                    .channels
                    .iter()
                    .filter(|channel| !refused(channel))
                    .cloned()
                    .collect(),
            );
        }

        let own: Vec<&Channel> = self
            .channels_cache
            .values()
            .chain(self.drops_watch_read.as_ref())
            .collect();
        let watch = self.drops_watch();

        for campaign in self.campaigns.values() {
            for channel in &own {
                let counts = channel.live && scheduler::streams_for(campaign, channel);

                if let Some(list) = live.get_mut(&campaign.id) {
                    list.retain(|c| c.login != channel.login);
                }

                if counts {
                    live.entry(campaign.id.clone())
                        .or_default()
                        .push((*channel).clone());
                }
            }

            if let Some((_, watched)) = watch.filter(|(id, _)| *id == campaign.id) {
                let read = own.iter().any(|c| c.login == watched.login);
                let listed = live
                    .get(&campaign.id)
                    .is_some_and(|list| list.iter().any(|c| c.login == watched.login));

                if !read && !listed {
                    live.entry(campaign.id.clone())
                        .or_default()
                        .push(watched.clone());
                }
            }
        }

        live
    }

    // ! The follow list serves the channel a campaign is watched on, and the followed channels
    // watched while no listed streamer fills a points slot, each when its option is on.
    pub(super) async fn refresh_follows(&mut self, now: tokio::time::Instant) {
        let for_drops = self.settings.drops.followed_first && self.settings.farms_campaigns();
        let fallback = self.follows_fallback();

        if !fallback {
            self.followed_live.clear();
            self.followed_live_at = None;
        }

        if !for_drops && !fallback {
            self.follows_retry.forget();

            return;
        }

        if self
            .followed_at
            .is_none_or(|at| now.duration_since(at) >= FOLLOWS_INTERVAL)
        {
            if !self.follows_retry.due(now) {
                return;
            }

            match self.client.followed_channels(FOLLOWS_MAX).await {
                Ok(read) => {
                    self.follows_read(read, now);
                    self.follows_retry.succeeded(now);
                }
                Err(error) => {
                    let problem = retried(&error).filter(|_| fallback);

                    self.follows_retry.failed(now, FOLLOWS_INTERVAL, problem);

                    // ! A Drop is watched all the same, on another channel.
                    if fallback || error == Error::Unauthorized {
                        self.handle_error(error).await;
                    } else {
                        tracing::info!(account = %self.login, %error, "the followed channels could not be read");
                    }

                    return;
                }
            }
        }

        if fallback
            && self
                .followed_live_at
                .is_none_or(|at| now.duration_since(at) >= FOLLOWED_LIVE_INTERVAL)
        {
            self.refresh_followed_live(now).await;
        }
    }

    fn follows_read(
        &mut self,
        read: crate::kick::channels::FollowsRead,
        now: tokio::time::Instant,
    ) {
        self.followed_off_air = read
            .channels
            .iter()
            .filter(|channel| channel.live == Some(false))
            .map(|channel| channel.slug.clone())
            .collect();
        self.followed = read.channels.into_iter().map(|c| c.slug).collect();
        self.followed_at = Some(now);
        self.followed_live_at = None;
    }

    pub(super) fn follows_fallback(&self) -> bool {
        self.settings.channel_points.follows.enabled && self.settings.farms_points()
    }

    // ! In follow order, the listed streamers left out (they are read with the
    // list already), until the account's slots could all be filled, then a few
    // more: the ones that take over when a channel is left. A channel left is
    // read too, not counted: it comes back once nothing else is live.
    async fn refresh_followed_live(&mut self, now: tokio::time::Instant) {
        let listed: HashSet<&str> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|s| s.login.as_str())
            .collect();
        let candidates: Vec<String> = self
            .followed
            .iter()
            .filter(|login| {
                !listed.contains(login.as_str())
                    && !self.unwatchable.contains_key(*login)
                    && !self.settings.exclusions.excludes_channel(login)
            })
            .take(CHANNEL_READS_MAX)
            .cloned()
            .collect();
        let places = self.settings.slots();
        let mut spare_reads = SPARE_READS;
        let mut live: Vec<Channel> = Vec::new();

        for login in candidates {
            let ready = live
                .iter()
                .filter(|channel| !self.kept_off(&channel.id))
                .count();

            if ready >= places {
                if spare_reads == 0 {
                    break;
                }

                spare_reads -= 1;
            }

            match self.client.channel(&login).await {
                Ok(channel) => {
                    let channel = to_domain_channel(&channel);

                    if channel.live
                        && !scheduler::points_refused(
                            &self.settings,
                            self.campaigns.values(),
                            &channel,
                            Timestamp::now(),
                        )
                    {
                        match self.client.points_balance(&login).await {
                            Ok(None) if self.points_refused(&login) => {}
                            Err(Error::Unauthorized) => {
                                self.handle_error(Error::Unauthorized).await;

                                return;
                            }
                            Ok(Some(_)) => {
                                self.points_answered(&login);
                                live.push(channel);
                            }
                            // ! One whose answer is lost, or refused once, keeps its place.
                            Ok(None) | Err(_) => live.push(channel),
                        }
                    }
                }
                Err(Error::Unauthorized) => {
                    self.handle_error(Error::Unauthorized).await;

                    return;
                }
                Err(error) => {
                    tracing::debug!(account = %self.login, channel = %login, %error, "followed channel lookup failed");
                }
            }
        }

        self.followed_live = live;
        self.followed_live_at = Some(now);
    }

    // ! A live channel of the streamer list, else one the account follows, else the first of the
    // site's most-viewed live channels, never one the account keeps out.
    pub(super) async fn idle_channel(&mut self) -> Option<(Channel, IdleReason)> {
        if let Some(channel) = self.listed_for_xp() {
            return Some((channel, IdleReason::Listed));
        }

        self.read_follows_for_xp().await;

        if let Some(channel) = self.followed_for_xp().await {
            return Some((channel, IdleReason::Followed));
        }

        let top = self
            .client
            .category_livestreams(None, LIVE_LOOKUP_LIMIT)
            .await
            .ok()?;

        top.into_iter()
            .map(live_channel)
            .find(|channel| self.allowed_for_xp(channel))
            .map(|channel| (channel, IdleReason::MostViewed))
    }

    // ! A live channel that comes before the one watched for XP, never one of the same standing.
    // The followed ones are tried once per read of the follows.
    pub(super) async fn better_idle_channel(
        &mut self,
        watched: IdleReason,
    ) -> Option<(Channel, IdleReason)> {
        if watched == IdleReason::Listed {
            return None;
        }

        if let Some(channel) = self.listed_for_xp() {
            return Some((channel, IdleReason::Listed));
        }

        if watched == IdleReason::Followed {
            return None;
        }

        self.read_follows_for_xp().await;

        if self.xp_follows_tried == self.followed_at {
            return None;
        }

        self.followed_for_xp()
            .await
            .map(|channel| (channel, IdleReason::Followed))
    }

    pub(super) fn idle_reason(&self, login: &str) -> IdleReason {
        let listed = self
            .settings
            .channel_points
            .streamers
            .iter()
            .any(|streamer| streamer.enabled && streamer.login == login);

        if listed {
            IdleReason::Listed
        } else if self.followed.iter().any(|followed| followed == login) {
            IdleReason::Followed
        } else {
            IdleReason::MostViewed
        }
    }

    fn allowed_for_xp(&self, channel: &Channel) -> bool {
        !channel.id.eq_ignore_ascii_case(&self.own_channel)
            && !self.unwatchable.contains_key(&channel.login)
            && !self.kept_off(&channel.id)
            && !scheduler::idle_refused(
                &self.settings,
                self.campaigns.values(),
                channel,
                Timestamp::now(),
            )
    }

    fn listed_for_xp(&self) -> Option<Channel> {
        self.settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| streamer.enabled)
            .filter_map(|streamer| self.channels_cache.get(&streamer.login))
            .find(|channel| channel.live && self.allowed_for_xp(channel))
            .cloned()
    }

    // ! Only where the follows were not read already for the Drops or the channel points.
    async fn read_follows_for_xp(&mut self) {
        let now = tokio::time::Instant::now();
        let due = |at: Option<tokio::time::Instant>| {
            at.is_none_or(|at| now.duration_since(at) >= FOLLOWS_INTERVAL)
        };

        if !due(self.followed_at) || !due(self.xp_follows_asked_at) {
            return;
        }

        self.xp_follows_asked_at = Some(now);

        match self.client.followed_channels(FOLLOWS_MAX).await {
            Ok(read) => self.follows_read(read, now),
            Err(Error::Unauthorized) => self.handle_error(Error::Unauthorized).await,
            // ! Another channel is watched all the same.
            Err(error) => {
                tracing::info!(account = %self.login, %error, "the followed channels could not be read");
            }
        }
    }

    // ! The first followed channel on air, the listed ones left out: those turned off in the list
    // stay unwatched.
    async fn followed_for_xp(&mut self) -> Option<Channel> {
        self.xp_follows_tried = self.followed_at;

        let listed: HashSet<&str> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|streamer| streamer.login.as_str())
            .collect();
        let candidates: Vec<String> = self
            .followed
            .iter()
            .filter(|login| {
                !listed.contains(login.as_str())
                    && !self.followed_off_air.contains(*login)
                    && !self.unwatchable.contains_key(*login)
                    && !self.settings.exclusions.excludes_channel(login)
            })
            .take(XP_FOLLOWS_TRIED)
            .cloned()
            .collect();

        for login in candidates {
            match self.client.channel(&login).await {
                Ok(channel) => {
                    let channel = to_domain_channel(&channel);

                    if !channel.live {
                        self.followed_off_air.insert(login);
                    } else if self.allowed_for_xp(&channel) {
                        return Some(channel);
                    }
                }
                Err(Error::Unauthorized) => {
                    self.handle_error(Error::Unauthorized).await;

                    return None;
                }
                Err(error) => {
                    tracing::debug!(account = %self.login, channel = %login, %error, "followed channel lookup failed");
                }
            }
        }

        None
    }
}

fn live_channel(live: crate::kick::channels::LiveChannel) -> Channel {
    Channel {
        id: live.slug.clone(),
        login: live.slug,
        display_name: live.username,
        avatar_url: None,
        live: true,
        broadcast_id: None,
        viewers: Some(u64::from(live.viewers)),
        category: live.category.as_ref().map(to_domain_category),
        title: live.title,
    }
}
