use super::*;

impl<T: KickApi> AccountMiner<T> {
    // ! `kick::drops::progress` answers every campaign's progress in one bulk
    // read: no per-campaign request.
    pub(super) async fn refresh_progress(&mut self) -> Result<()> {
        let progress = self.client.drops_progress().await?;

        self.observe_progress(progress).await;

        Ok(())
    }

    pub(super) async fn observe_progress(&mut self, progress: Vec<DropProgress>) {
        let moved = self.moved_progress(&progress);

        // ! Only the campaign actually mined says the watched channel itself
        // credits something: `rotate_stalled_channel` reads this.
        if let Some(mined) = self.active_drop_campaign() {
            if moved.iter().any(|(_, read)| read.campaign_id == mined) {
                self.drop_credit_at = Timestamp::now();
                self.drop_progress_at = Some(self.drop_credit_at);
            }
        }

        self.keep_progress(progress);
        self.rebuild_campaigns().await;
        self.tell_progress(moved);
    }

    fn moved_progress(&self, progress: &[DropProgress]) -> Vec<(u32, DropProgress)> {
        let starting = self.progress_at.and_then(|_| {
            self.slots.iter().find_map(|slot| match &slot.purpose {
                SlotPurpose::Drop {
                    campaign_id,
                    drop_id,
                } if !self.progress.keys().any(|(id, _)| id == campaign_id) => {
                    Some((campaign_id, drop_id))
                }
                _ => None,
            })
        });

        progress
            .iter()
            .filter(|read| !read.claimed)
            .filter_map(|read| {
                let previous = self
                    .progress
                    .get(&(read.campaign_id.clone(), read.reward_id.clone()))
                    .map(|before| before.progress_minutes)
                    .or_else(|| {
                        (starting == Some((&read.campaign_id, &read.reward_id))).then_some(0)
                    })?;

                (read.progress_minutes > previous).then(|| (previous, read.clone()))
            })
            .collect()
    }

    fn tell_progress(&mut self, moved: Vec<(u32, DropProgress)>) {
        for (previous, read) in moved {
            let Some((campaign_name, drop_name, required)) =
                self.campaigns.get(&read.campaign_id).and_then(|campaign| {
                    campaign
                        .drops
                        .iter()
                        .find(|drop| drop.id == read.reward_id)
                        .map(|drop| {
                            (
                                campaign.name.clone(),
                                drop.name.clone(),
                                drop.required_minutes,
                            )
                        })
                })
            else {
                continue;
            };
            let current = read.progress_minutes.min(required);
            let event = self
                .emit(
                    EventKind::DropProgress,
                    format!("{drop_name}: {current}/{required} min ({campaign_name})"),
                )
                .context(EventContext {
                    current: Some(current),
                    previous_minutes: Some(previous.min(required)),
                    required: Some(required),
                    ..EventContext::drop(&read.campaign_id, &read.reward_id)
                });

            self.publish(event);
        }
    }

    pub(super) fn keep_progress(&mut self, progress: Vec<DropProgress>) {
        self.progress = progress
            .into_iter()
            .map(|p| ((p.campaign_id.clone(), p.reward_id.clone()), p))
            .collect();
    }

    // ! Catalogue campaigns are read fresh every tick (the shared client
    // refreshes the catalogue itself every 5 min, `drops_api.rs`): this
    // account's own progress, claim state and learned link state are
    // layered on top of that shared copy.
    pub(super) async fn rebuild_campaigns(&mut self) {
        let catalog_campaigns = self.context.catalog.read().await.campaigns.clone();
        let now = Timestamp::now();
        let excluded = self.settings.ignored_drop_ids();

        let mut campaigns: HashMap<String, Campaign> = HashMap::new();

        for mut campaign in catalog_campaigns {
            for drop in &mut campaign.drops {
                if let Some(progress) = self.progress.get(&(campaign.id.clone(), drop.id.clone())) {
                    drop.current_minutes = progress.progress_minutes;
                    drop.claimed = drop.claimed || progress.claimed;
                }

                if self.claims.claimed(&campaign.id, &drop.id) {
                    drop.claimed = true;
                }

                drop.claimable = drop.is_claimable();
            }

            let progress_linked = campaign.drops.iter().find_map(|drop| {
                self.progress
                    .get(&(campaign.id.clone(), drop.id.clone()))?
                    .linked
            });

            campaign.linked = progress_linked;

            // ! A claim that went through proves the link, whatever the progress says; one refused
            // for it holds only until the progress shows the account linked since.
            if let Some((linked, connect_url)) = self.linked_state.get(&campaign.id) {
                campaign.linked = Some(*linked || progress_linked == Some(true));

                if campaign.connect_url.is_none() {
                    campaign.connect_url.clone_from(connect_url);
                }
            }

            campaign.in_inventory = campaign.drops.iter().any(|drop| {
                self.progress
                    .contains_key(&(campaign.id.clone(), drop.id.clone()))
            });

            campaigns.insert(campaign.id.clone(), campaign);
        }

        // ! A category whose campaign just finished this pass lifts a
        // sibling's set-aside (`setaside::observe_all`).
        let lifted_categories: HashSet<String> = campaigns
            .values()
            .filter(|c| c.finished(now, &excluded) && !self.claims.finished.contains(&c.id))
            .map(|c| c.category.id.clone())
            .collect();

        for campaign in campaigns.values().filter(|c| c.finished(now, &excluded)) {
            if self.claims.finish(&campaign.id) {
                self.tell_finished(&campaign.id, &campaign.name);
            }
        }

        let retried = setaside::observe_all(
            &mut self.set_aside,
            &campaigns,
            &excluded,
            &self.settings.farm.reward_priority(),
            &lifted_categories,
            now,
        );

        for (campaign_id, drop_id, retry_at, first, notify) in retried {
            self.set_aside_campaign(&campaign_id, &drop_id, retry_at, first, notify);
        }

        self.campaigns = campaigns;
    }

    pub(super) fn active_drop_campaign(&self) -> Option<String> {
        self.slots.iter().find_map(|slot| match &slot.purpose {
            SlotPurpose::Drop { campaign_id, .. } => Some(campaign_id.clone()),
            _ => None,
        })
    }
}
