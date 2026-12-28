use super::*;

impl<T: KickApi> AccountMiner<T> {
    // ! `kick::points::balance` for listed channels every 5 min, only while
    // the plan may watch them for points.
    pub(super) async fn refresh_points(&mut self, now: tokio::time::Instant) {
        if !self.settings.farms_points() {
            return;
        }

        let streamers = self.settings.channel_points.streamers.clone();

        for streamer in streamers.iter().filter(|streamer| streamer.enabled) {
            let login = &streamer.login;
            // ! Only a balance read last time is a base: after a channel
            // without points, its first balance is no earning.
            let had_before = self
                .streamer_points
                .get(login)
                .is_some_and(|state| state.enabled);
            let due = self
                .points_at
                .get(login)
                .is_none_or(|at| now.duration_since(*at) >= POINTS_INTERVAL);

            if !due {
                continue;
            }

            match self.client.points_balance(login).await {
                Ok(Some(balance)) => {
                    self.points_at.insert(login.clone(), now);
                    self.points_answered(login);

                    let subscribed = self.client.points_subscribed(login).await.unwrap_or(false);
                    let previous = self
                        .streamer_points
                        .entry(login.clone())
                        .or_default()
                        .balance;
                    let delta = balance - previous;
                    let earned = if had_before { delta.max(0) } else { 0 };

                    if had_before && delta != 0 {
                        self.note_balance_change(login, delta, balance);
                    }

                    let state = self.streamer_points.entry(login.clone()).or_default();

                    state.balance = balance;
                    state.earned_session = state.earned_session.saturating_add(earned);
                    state.enabled = true;
                    state.subscribed = subscribed;
                    self.keep_credited_balance(login);
                }
                Ok(None) => {
                    self.points_at.insert(login.clone(), now);

                    if self.points_refused(login) {
                        self.points_off.insert(login.clone());
                        self.streamer_points
                            .entry(login.clone())
                            .or_default()
                            .enabled = false;
                    }
                }
                // ! An answer that names no balance says nothing of the channel.
                Err(Error::InvalidResponse(error)) => {
                    self.points_at.insert(login.clone(), now);

                    tracing::debug!(account = %self.login, channel = %login, %error, "channel points not read");
                }
                // ! A failed read waits its interval like a good one: asked again at every pass,
                // every listed channel would go on knocking at a refusal.
                Err(error) => {
                    self.points_at.insert(login.clone(), now);
                    self.handle_error(error).await;
                }
            }

            if self.stopped_for_sign_in() {
                return;
            }
        }
    }

    pub(super) fn points_answered(&mut self, login: &str) {
        self.points_refusals.remove(login);
        self.points_off.remove(login);
    }

    // ! `true` once Kick said twice in a row that the channel has no channel points: it says the
    // same of a channel it does not know, whose answers are not counted.
    pub(super) fn points_refused(&mut self, login: &str) -> bool {
        if self.missing_channels.contains_key(login) {
            return false;
        }

        let reads = self.points_refusals.entry(login.to_owned()).or_default();

        *reads = reads.saturating_add(1);

        *reads >= gone::CONFIRMED_AFTER
    }

    fn note_balance_change(&mut self, login: &str, delta: i64, balance: i64) {
        let (kind, title) = if delta > 0 {
            self.stats.points_earned = self.stats.points_earned.saturating_add(delta);
            self.share_points(login, delta);

            (
                EventKind::PointsEarned,
                format!("Earned {delta} points on {login}"),
            )
        } else {
            (
                EventKind::PointsSpent,
                format!("Spent {} points on {login}", -delta),
            )
        };

        let mut context = EventContext::channel(login.to_owned());

        context.earned = (delta > 0).then_some(delta);
        context.spent = (delta < 0).then_some(-delta);
        context.balance = Some(balance);

        let event = self.emit(kind, title).context(context);

        self.publish(event);
    }
}
