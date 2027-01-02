use super::*;

// ! The `status` of the journal line telling a claim Kick answered without a
// refusal but the account's own progress does not show as claimed.
const UNCONFIRMED_CLAIM: &str = "NOT_CONFIRMED";

impl<T: KickApi> AccountMiner<T> {
    pub(super) async fn claim_available_drops(&mut self) {
        self.tell_ready_drops();

        if !self.settings.drops.auto_claim {
            return;
        }

        self.claims.forget_stale_refusals(&self.campaigns);
        self.claims.forget_stale_told_unlinked(&self.campaigns);
        self.claims.forget_stale_failures(&self.campaigns);

        let settings = &self.settings;
        let ignored = &settings.ignored_drop_ids();
        let claimable: Vec<(String, String, String, String)> = self
            .campaigns
            .values()
            .flat_map(|campaign| {
                campaign
                    .drops
                    .iter()
                    .filter(|drop| {
                        drop.claimable && scheduler::auto_claims(settings, campaign, drop, ignored)
                    })
                    .map(|drop| {
                        (
                            campaign.id.clone(),
                            campaign.name.clone(),
                            drop.id.clone(),
                            drop.name.clone(),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect();

        let now = Timestamp::now();

        for (campaign_id, campaign_name, drop_id, drop_name) in claimable {
            if self.claims.claimed(&campaign_id, &drop_id)
                || !self.claims.due_for_retry(&campaign_id, &drop_id, now)
                || !self
                    .claims
                    .claim_due(&campaign_id, &drop_id, tokio::time::Instant::now())
            {
                continue;
            }

            let answer = self.client.claim_drop(&drop_id, &campaign_id).await;

            if answer.is_ok() {
                self.claims.claim_answered(&campaign_id, &drop_id);
            }

            match answer {
                Ok(ClaimOutcome::Claimed) => match self
                    .claim_confirmed(&campaign_id, &drop_id)
                    .await
                {
                    Ok(true) => self.claimed(&campaign_id, &campaign_name, &drop_id, &drop_name),
                    Ok(false) => self.claim_unconfirmed(&campaign_id, &drop_id),
                    Err(error) => self.handle_error(error).await,
                },
                Ok(ClaimOutcome::AlreadyClaimed) => {
                    self.claimed(&campaign_id, &campaign_name, &drop_id, &drop_name);
                }
                // ! The claim itself is retried only after its own backoff,
                // same as a refusal; the
                // message is still told once, and again once the account
                // links (a fresh catalogue read clears the backoff entry).
                Ok(ClaimOutcome::NeedsAccountLink { connect_url }) => self.claim_needs_link(
                    &campaign_id,
                    &campaign_name,
                    &drop_id,
                    &drop_name,
                    &connect_url,
                ),
                Ok(ClaimOutcome::Refused(status)) => {
                    let linked = self.campaigns.get(&campaign_id).and_then(|c| c.linked);

                    if self
                        .claims
                        .refuse(&campaign_id, &drop_id, linked, RefusalKind::Refused, now)
                    {
                        self.tell_refused(&campaign_id, &drop_id, &status);
                    }
                }
                Err(error) => {
                    self.claims
                        .claim_failed(&campaign_id, &drop_id, tokio::time::Instant::now());

                    if matches!(error, Error::ClaimRefused(_)) {
                        self.claims.claim_rejected(&campaign_id, &drop_id);
                    }

                    self.handle_error(error).await;
                }
            }
        }
    }

    // ! One Drop stands for all those of its publisher account, each with its own page to link it.
    fn told_of_same_account(&self, campaign_id: &str, drop_id: &str) -> bool {
        let account =
            |campaign: &Campaign| (campaign.category.id.clone(), campaign.connect_url.clone());
        let Some(own) = self.campaigns.get(campaign_id).map(account) else {
            return false;
        };

        self.campaigns
            .values()
            .filter(|campaign| account(campaign) == own)
            .flat_map(|campaign| campaign.drops.iter().map(move |drop| (campaign, drop)))
            .filter(|(_, drop)| drop.id != drop_id)
            .any(|(campaign, drop)| {
                self.claims.told_unlinked(&campaign.id, &drop.id)
                    || self.told_unlinked_before(&drop.id)
            })
    }

    fn told_unlinked_before(&self, drop_id: &str) -> bool {
        self.context
            .store
            .told_unlinked(&self.id, drop_id)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "the journal could not be read");

                false
            })
    }

    pub(super) async fn claim_drop_id(&mut self, drop_id: &str) -> Result<()> {
        let Some((campaign_id, campaign_name, drop_name)) = self
            .campaigns
            .values()
            .flat_map(|campaign| campaign.drops.iter().map(move |drop| (campaign, drop)))
            .filter(|(_, drop)| drop.id == drop_id)
            .max_by_key(|(_, drop)| drop.claimable && !drop.claimed)
            .map(|(campaign, drop)| {
                (
                    campaign.id.clone(),
                    campaign.name.clone(),
                    drop.name.clone(),
                )
            })
        else {
            return Err(Error::InvalidRequest("drop not found".into()));
        };

        match self.client.claim_drop(drop_id, &campaign_id).await? {
            ClaimOutcome::Claimed => {
                if self.claim_confirmed(&campaign_id, drop_id).await? {
                    self.claimed(&campaign_id, &campaign_name, drop_id, &drop_name);

                    Ok(())
                } else {
                    self.claim_unconfirmed(&campaign_id, drop_id);

                    Err(Error::ClaimRefused(UNCONFIRMED_CLAIM.to_owned()))
                }
            }
            ClaimOutcome::AlreadyClaimed => {
                self.claimed(&campaign_id, &campaign_name, drop_id, &drop_name);

                Ok(())
            }
            ClaimOutcome::NeedsAccountLink { connect_url } => {
                self.claim_needs_link(
                    &campaign_id,
                    &campaign_name,
                    drop_id,
                    &drop_name,
                    &connect_url,
                );

                Err(Error::GameAccountNotLinked(connect_url))
            }
            ClaimOutcome::Refused(status) => Err(Error::ClaimRefused(status)),
        }
    }

    fn claim_needs_link(
        &mut self,
        campaign_id: &str,
        campaign_name: &str,
        drop_id: &str,
        drop_name: &str,
        connect_url: &str,
    ) {
        let linked = self.campaigns.get(campaign_id).and_then(|c| c.linked);

        self.linked_state.insert(
            campaign_id.to_owned(),
            (false, Some(connect_url.to_owned())),
        );
        self.claims.refuse(
            campaign_id,
            drop_id,
            linked,
            RefusalKind::NeedsLink,
            Timestamp::now(),
        );

        // ! Noted last: one that another Drop of its account silences is told once that one is gone.
        if !self.claims.told_unlinked(campaign_id, drop_id)
            && !self.told_unlinked_before(drop_id)
            && !self.told_of_same_account(campaign_id, drop_id)
            && self.claims.tell_unlinked(campaign_id, drop_id)
        {
            self.tell_unlinked(campaign_id, campaign_name, drop_id, drop_name, connect_url);
        }
    }

    // ! A 2xx without a refusal `type` is no proof: Kick can answer one with
    // an empty body. Only the account's own progress, read right after,
    // says whether the drop was claimed.
    async fn claim_confirmed(&mut self, campaign_id: &str, drop_id: &str) -> Result<bool> {
        let progress = self.client.drops_progress().await?;
        let confirmed = claim_reached(&progress, campaign_id, drop_id);

        self.keep_progress(progress);

        Ok(confirmed)
    }

    // ! Once per drop: a second claim of a gain already known (the dashboard
    // then an automation, Kick answering "already claimed") changes nothing
    // and tells nothing again.
    fn claimed(&mut self, campaign_id: &str, campaign_name: &str, drop_id: &str, drop_name: &str) {
        if let Some(drop) = self
            .campaigns
            .get_mut(campaign_id)
            .and_then(|campaign| campaign.drops.iter_mut().find(|drop| drop.id == drop_id))
        {
            drop.claimed = true;
        }

        if self.claims.claimed(campaign_id, drop_id) {
            return;
        }

        self.claims.note_claimed(campaign_id, drop_id);
        self.drop_dates.insert(drop_id.to_owned(), Timestamp::now());
        self.linked_state
            .insert(campaign_id.to_owned(), (true, None));
        self.tell_claimed(campaign_id, campaign_name, drop_id, drop_name);
    }

    // ! Told once like a refusal, and retried only after its own backoff
    // elapses, not at every tick: Kick's "already claimed" answer then
    // settles a claim that did go through.
    fn claim_unconfirmed(&mut self, campaign_id: &str, drop_id: &str) {
        let linked = self.campaigns.get(campaign_id).and_then(|c| c.linked);

        if self.claims.refuse(
            campaign_id,
            drop_id,
            linked,
            RefusalKind::Unconfirmed,
            Timestamp::now(),
        ) {
            self.tell_refused(campaign_id, drop_id, UNCONFIRMED_CLAIM);
        }
    }

    fn tell_claimed(
        &mut self,
        campaign_id: &str,
        campaign_name: &str,
        drop_id: &str,
        drop_name: &str,
    ) {
        self.share_claim(campaign_id, drop_id, drop_name);

        let required = self
            .campaigns
            .get(campaign_id)
            .and_then(|campaign| campaign.drops.iter().find(|drop| drop.id == drop_id))
            .map(|drop| drop.required_minutes);
        let event = self
            .emit(
                EventKind::DropClaimed,
                format!("Claimed {drop_name} ({campaign_name})"),
            )
            .context(EventContext {
                required,
                ..EventContext::drop(campaign_id, drop_id)
            });

        self.publish(event);
    }

    fn tell_unlinked(
        &mut self,
        campaign_id: &str,
        campaign_name: &str,
        drop_id: &str,
        drop_name: &str,
        connect_url: &str,
    ) {
        let mut context = EventContext::drop(campaign_id.to_owned(), drop_id.to_owned());

        context.reason = Some(connect_url.to_owned());
        context.drop_name = Some(drop_name.to_owned());
        context.campaign_name = Some(campaign_name.to_owned());

        let event = self
            .emit(
                EventKind::DropUnlinked,
                format!("{drop_name} is done: link the publisher account to claim it"),
            )
            .context(context)
            .site(SiteEventDetail::ActionNeeded {
                action: ActionEvent {
                    reason: ActionReason::AccountLinkRequired,
                    campaign_id: Some(campaign_id.to_owned()),
                    campaign_name: Some(campaign_name.to_owned()),
                    drop_name: Some(drop_name.to_owned()),
                    url: Some(connect_url.to_owned()),
                },
            });

        self.publish(event);
    }

    fn tell_refused(&mut self, campaign_id: &str, drop_id: &str, status: &str) {
        let mut context = EventContext::drop(campaign_id.to_owned(), drop_id.to_owned());

        context.status = Some(status.to_owned());

        let event = self
            .emit(
                EventKind::Error,
                format!("Kick refused the claim ({status})"),
            )
            .context(context);

        self.publish(event);
    }

    pub(super) fn tell_finished(&mut self, campaign_id: &str, campaign_name: &str) {
        let site =
            self.campaigns
                .get(campaign_id)
                .map(|campaign| SiteEventDetail::CampaignFinished {
                    campaign: CampaignEvent {
                        id: campaign.id.clone(),
                        name: campaign.name.clone(),
                        game_name: Some(campaign.category.name.clone()),
                        drops_claimed: u32::try_from(
                            campaign.drops.iter().filter(|drop| drop.claimed).count(),
                        )
                        .unwrap_or(u32::MAX),
                    },
                });
        let mut event = self
            .emit(
                EventKind::CampaignFinished,
                format!("Finished {campaign_name}"),
            )
            .context(EventContext::campaign(campaign_id.to_owned()));

        event.site.extend(site);

        self.publish(event);
    }
}

fn claim_reached(progress: &[DropProgress], campaign_id: &str, drop_id: &str) -> bool {
    progress.iter().any(|reward| {
        reward.campaign_id == campaign_id && reward.reward_id == drop_id && reward.claimed
    })
}
