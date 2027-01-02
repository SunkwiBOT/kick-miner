use super::*;
use crate::error::NetworkErrorKind;
use crate::i18n;
use crate::kick::predictions::{LatestPrediction, RefusalReason, VoteOutcome};
use miner_kit::account::site_events::PredictionEvent as SitePrediction;
use miner_kit::predictions::{
    self, BetResult, BetTiming, NoBet, PredictionBet, PredictionEvent, PredictionSettings, Skip,
    Verdict, MIN_PREDICTION_POINTS,
};
use reqwest::StatusCode;

// ! Kick pushes predictions on a socket the app does not open: a listed live
// channel is read every `PREDICTIONS_IDLE_INTERVAL`, one with an open
// prediction or an unsettled bet at every pass.
const PREDICTIONS_IDLE_INTERVAL: Duration = Duration::from_secs(60);
// ! A prediction often settles after its stream ended: its channel is still read this long.
const WATCHED_OFFLINE_FOR: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone)]
pub(super) struct PlacedBet {
    stake: i64,
    login: String,
    channel_id: String,
    title: String,
    outcome_id: String,
    outcome: String,
}

// ! Why an open prediction has no bet yet: told once it closes, or once another takes its place.
pub(super) struct HeldBet {
    event: PredictionEvent,
    login: String,
    skip: Skip,
    context: EventContext,
}

#[derive(Default)]
pub(super) struct Bets {
    polled_at: HashMap<String, tokio::time::Instant>,
    // ! By login, the channels whose last read failed: read again only once the idle interval
    // has passed, even with a prediction open.
    failing: HashSet<String>,
    // ! By login: a prediction still open, or settled after a bet not told yet.
    watching: HashSet<String>,
    pending: Vec<(PredictionEvent, String, Timestamp)>,
    pub(super) tried: HashSet<String>,
    pub(super) placed: HashMap<String, PlacedBet>,
    pub(super) told: HashMap<String, Skip>,
    // ! By login, the last prediction settled there: only a channel's latest one is ever read back.
    pub(super) settled: HashMap<String, String>,
    // ! By login, the latest prediction read there: what was kept for an earlier one is let go.
    latest: HashMap<String, String>,
    // ! By login, since when a channel with a prediction still watched is offline.
    offline_since: HashMap<String, tokio::time::Instant>,
}

impl Bets {
    pub(super) fn watch<'a>(&mut self, logins: impl Iterator<Item = &'a str>) {
        self.watching.extend(logins.map(str::to_owned));
    }
}

// ! Said once, at the close, whatever the timing.
const HELD_SKIPS: [Skip; 7] = [
    Skip::TitleFiltered,
    Skip::OutcomeNotFound,
    Skip::OutcomeAmbiguous,
    Skip::NoRule,
    Skip::RuleNotDrawn,
    Skip::OddsTooLow,
    Skip::NothingToWin,
];

// ! A failure that proves the bet did not go: refused, or never sent. Any other may hide one
// Kick took, whose stake stays counted.
pub(super) fn surely_not_taken(error: &Error) -> bool {
    match error {
        Error::Unauthorized
        | Error::Rejected(..)
        | Error::Blocked(_)
        | Error::Transport(NetworkErrorKind::Connect) => true,
        Error::Status(status) => status.is_client_error() && *status != StatusCode::REQUEST_TIMEOUT,
        _ => false,
    }
}

impl<T: KickApi> AccountMiner<T> {
    // ! Only while this account's prediction history is on; a failed write
    // costs the history its line, never the bet.
    pub(super) fn record_prediction(&self, write: impl FnOnce(&Store, &str) -> Result<()>) {
        if !self.settings.channel_points.prediction_history {
            return;
        }

        if let Err(error) = write(&self.context.store, &self.id) {
            tracing::warn!(account = %self.login, %error, "prediction history write failed");
        }
    }

    fn reads_predictions(&self, streamer: &StreamerSettings) -> bool {
        streamer.enabled
            && (self.settings.channel_points.records_predictions(streamer)
                || (self.settings.farms_points()
                    && self.settings.channel_points.follows_predictions(streamer)))
    }

    pub(super) async fn refresh_predictions(&mut self, now: tokio::time::Instant) {
        self.age_offline_watches(now);

        let logins: Vec<String> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .filter(|streamer| {
                self.reads_predictions(streamer) || self.bets.watching.contains(&streamer.login)
            })
            .map(|streamer| streamer.login.clone())
            .filter(|login| self.is_live(login) || self.bets.watching.contains(login))
            .collect();

        for login in logins {
            // ! A channel turned off is out of the channels read: its bet waits for its result alone.
            let due = (self.bets.watching.contains(&login)
                && !self.bets.failing.contains(&login)
                && self.channels_cache.contains_key(&login))
                || self
                    .bets
                    .polled_at
                    .get(&login)
                    .is_none_or(|at| now.duration_since(*at) >= PREDICTIONS_IDLE_INTERVAL);

            if !due {
                continue;
            }

            match self.client.latest_prediction(&login).await {
                Ok(latest) => {
                    self.bets.polled_at.insert(login.clone(), now);
                    self.bets.failing.remove(&login);

                    match latest {
                        Some(latest) => self.consider_prediction(&login, latest),
                        None => {
                            self.bets.watching.remove(&login);
                        }
                    }
                }
                Err(error) => {
                    self.bets.polled_at.insert(login.clone(), now);
                    self.bets.failing.insert(login.clone());
                    self.handle_error(error).await;
                }
            }

            if self.stopped_for_sign_in() {
                return;
            }
        }
    }

    pub(super) fn is_live(&self, login: &str) -> bool {
        self.channels_cache.get(login).is_some_and(|c| c.live)
    }

    // ! A channel gone offline with its prediction still open or its bet unsettled is read
    // for `WATCHED_OFFLINE_FOR` more, then let go. One turned off is not offline: it is read until
    // that prediction ends. One that left the list is let go.
    fn age_offline_watches(&mut self, now: tokio::time::Instant) {
        let watching: Vec<String> = self.bets.watching.iter().cloned().collect();

        for login in watching {
            let Some(channel) = self.channels_cache.get(&login) else {
                let mut streamers = self.settings.channel_points.streamers.iter();

                self.bets.offline_since.remove(&login);

                if !streamers.any(|streamer| streamer.login == login) {
                    self.bets.watching.remove(&login);
                }

                continue;
            };

            if channel.live {
                self.bets.offline_since.remove(&login);

                continue;
            }

            let since = *self.bets.offline_since.entry(login.clone()).or_insert(now);

            if now.duration_since(since) >= WATCHED_OFFLINE_FOR {
                self.bets.watching.remove(&login);
                self.bets.offline_since.remove(&login);
            }
        }

        let watching = &self.bets.watching;

        self.bets
            .offline_since
            .retain(|login, _| watching.contains(login));
    }

    // ! Only a channel's latest prediction is ever read back: what was kept for an earlier
    // one there would never be settled.
    fn forget_earlier_predictions(&mut self, login: &str, latest: &str) {
        self.bets.latest.insert(login.to_owned(), latest.to_owned());
        self.bets
            .placed
            .retain(|id, bet| bet.login != login || id == latest);

        let current: HashSet<&str> = self
            .bets
            .latest
            .values()
            .map(String::as_str)
            .chain(
                self.bets
                    .pending
                    .iter()
                    .map(|(event, _, _)| event.id.as_str()),
            )
            .collect();

        // ! Never read closed, one that waited for its conditions still says which was missing.
        let missed: Vec<String> = self
            .held_bets
            .iter()
            .filter(|(id, held)| held.login == login && id.as_str() != latest)
            .map(|(id, _)| id.clone())
            .collect();

        self.bets.tried.retain(|id| current.contains(id.as_str()));
        self.bets.told.retain(|id, _| current.contains(id.as_str()));

        for id in missed {
            if let Some(held) = self.held_bets.remove(&id) {
                self.no_bet(&held.event, login, held.skip, held.context);
                self.bets.told.remove(&id);
            }
        }
    }

    // ! The one place a prediction is let go without a bet: the reason goes to
    // its history row and, once per prediction and reason, to the journal, never
    // to the recent events or the notifications since nothing happened.
    fn no_bet(&mut self, event: &PredictionEvent, login: &str, skip: Skip, context: EventContext) {
        self.held_bets.remove(&event.id);

        if self.bets.told.get(&event.id) == Some(&skip) {
            return;
        }

        self.bets.told.insert(event.id.clone(), skip);
        self.record_prediction(|store, account| {
            store.record_prediction_skip(account, &event.id, skip)
        });
        self.keep_no_bet(
            event,
            login,
            NoBet {
                skip,
                balance: context.balance,
                count: context.count.map(i64::from),
                required: context.required,
            },
        );

        let mut line = self
            .emit(EventKind::PredictionSkipped, String::new())
            .detail(event.title.clone())
            .context(EventContext {
                skip: Some(skip),
                prediction_id: Some(event.id.clone()),
                miner: Some(MinerKind::Points),
                channel: Some(login.to_owned()),
                ..context
            });
        line.title = i18n::event_text(i18n::FALLBACK, &line);

        self.publish(line);
    }

    // ! A prediction that closed before its bet time: no reason when a bet
    // went from elsewhere, and only "off" where this channel never bets.
    fn closed_unbet(&mut self, event: &PredictionEvent, login: &str) {
        if self.bets.placed.contains_key(&event.id) {
            return;
        }

        let betting = self
            .settings
            .channel_points
            .streamers
            .iter()
            .any(|s| s.login == login && self.settings.bets_on(s));
        let skip = if betting {
            Skip::ClosedBeforeBetTime
        } else {
            Skip::PredictionsOff
        };

        self.no_bet(event, login, skip, EventContext::default());
    }

    pub(super) fn consider_prediction(&mut self, login: &str, latest: LatestPrediction) {
        let LatestPrediction { event, vote } = latest;
        // ! A channel read for the result of its bet alone is not read for the prediction after it.
        let left_behind = self
            .bets
            .latest
            .get(login)
            .is_some_and(|latest| *latest != event.id)
            && !self
                .settings
                .channel_points
                .streamers
                .iter()
                .any(|s| s.login == login && self.reads_predictions(s));

        self.forget_earlier_predictions(login, &event.id);
        self.give_up_bets(Some(&event));

        if left_behind || self.bets.settled.get(login) == Some(&event.id) {
            self.bets.watching.remove(login);

            return;
        }

        if self.records(login) {
            self.record_prediction(|store, account| {
                store.record_prediction(account, login, &event, Timestamp::now())
            });
            self.keep_snapshot(login, &event);
        }

        self.virtual_seen(login, &event);

        if event.ended() && vote.is_none() {
            self.stake_never_placed(&event.id);
        }

        // ! Kick's own word on the account's bet: one placed elsewhere is kept
        // without a strategy, and its result told like the app's own.
        if let Some((outcome_id, amount)) = vote
            .and_then(|vote| Some((vote.outcome_id?, vote.amount)))
            .filter(|(_, amount)| *amount > 0)
        {
            self.record_prediction(|store, account| {
                store.record_prediction_made(account, &event.id, &outcome_id, amount)
            });
            self.stake_confirmed(&event.id, amount);

            if !self.bets.placed.contains_key(&event.id) {
                let outcome = event
                    .outcomes
                    .iter()
                    .find(|o| o.id == outcome_id)
                    .map(|o| o.title.clone())
                    .unwrap_or_default();

                self.bets.placed.insert(
                    event.id.clone(),
                    PlacedBet {
                        stake: amount,
                        login: login.to_owned(),
                        channel_id: event.channel_id.clone(),
                        title: event.title.clone(),
                        outcome_id,
                        outcome,
                    },
                );
            }
        }

        if event.ended() {
            self.bets.watching.remove(login);
            self.prediction_ended(&event, login);
            self.count_end(&event);

            return;
        }

        self.bets.watching.insert(login.to_owned());

        if event.status != predictions::event::ACTIVE {
            let queued = self.bets.pending.iter().any(|(p, _, _)| p.id == event.id);

            self.bets.pending.retain(|(p, _, _)| p.id != event.id);
            self.bets.tried.remove(&event.id);

            self.told_at_close(&event, login, queued);

            self.bets.told.remove(&event.id);

            return;
        }

        // ! None where the channel is read only for the result of its bet.
        let Some(settings) = self
            .settings
            .channel_points
            .streamers
            .iter()
            .find(|s| s.login == login && self.reads_predictions(s))
        else {
            return;
        };

        // ! The history wants the numbers at the bet time even where no bet goes.
        // ! A channel read only to settle its bet after its stream ended gets no new one.
        let betting = self.settings.bets_on(settings)
            && !self.bets.placed.contains_key(&event.id)
            && !self.betting.has_bet(&event.id)
            && self.is_live(login);

        if !(betting || self.settings.channel_points.records_predictions(settings))
            || self.bets.tried.contains(&event.id)
        {
            return;
        }

        // ! Where nothing bets, at the time a bet goes by default.
        let due = self
            .settings
            .channel_points
            .real_strategy(settings)
            .map_or_else(
                || predictions::bet_time(&event, &PredictionSettings::default()),
                |strategy| predictions::bet_time(&event, &strategy.predictions),
            );

        if let Some(pending) = self
            .bets
            .pending
            .iter_mut()
            .find(|(p, _, _)| p.id == event.id)
        {
            pending.0 = event;
        } else {
            self.bets.pending.push((event, login.to_owned(), due));
        }
    }

    fn hold_bet(
        &mut self,
        event: &PredictionEvent,
        login: &str,
        skip: Skip,
        context: EventContext,
    ) {
        self.held_bets.insert(
            event.id.clone(),
            HeldBet {
                event: event.clone(),
                login: login.to_owned(),
                skip,
                context,
            },
        );
    }

    // ! A bet that waited for its conditions to the end tells the last one missing.
    fn told_at_close(&mut self, event: &PredictionEvent, login: &str, queued: bool) {
        match self.held_bets.remove(&event.id) {
            Some(held) if !self.bets.placed.contains_key(&event.id) => {
                self.no_bet(event, login, held.skip, held.context);
            }
            _ if queued => self.closed_unbet(event, login),
            _ => {}
        }
    }

    // ! A resolved prediction pays the winning side its odds at the close, a
    // cancelled one gives every stake back: Kick tells no payout of its own.
    fn prediction_ended(&mut self, event: &PredictionEvent, login: &str) {
        self.bets.pending.retain(|(p, _, _)| p.id != event.id);
        self.bets.tried.remove(&event.id);
        self.told_at_close(event, login, false);
        self.bets.told.remove(&event.id);

        let Some(placed) = self.bets.placed.remove(&event.id) else {
            return;
        };

        self.bets.settled.insert(login.to_owned(), event.id.clone());

        let (result, points_won) =
            predictions::virtual_bets::payout(event, &placed.outcome_id, placed.stake, 0);

        self.record_prediction(|store, account| {
            store.record_prediction_result(account, &event.id, result, points_won)
        });
        self.keep_result_balance(login, &event.id, result);
        self.count_result(&event.id, result, points_won);

        let title = match result {
            BetResult::Win => {
                self.stats.predictions_won += 1;

                format!(
                    "Prediction won: +{points_won} points (staked {})",
                    placed.stake
                )
            }
            BetResult::Lose => {
                self.stats.predictions_lost += 1;

                format!("Prediction lost: -{} points", placed.stake)
            }
            BetResult::Refund => format!("Prediction refunded: {} points returned", placed.stake),
        };
        let prediction = SitePrediction {
            id: event.id.clone(),
            title: placed.title.clone(),
            channel_id: placed.channel_id.clone(),
            channel_login: placed.login.clone(),
            outcome: Some(placed.outcome.clone()),
            stake: u64::try_from(placed.stake).ok(),
            payout: (result == BetResult::Win)
                .then(|| u64::try_from(points_won).ok())
                .flatten(),
            refunded: result == BetResult::Refund,
        };
        let gain = u64::try_from(points_won - placed.stake)
            .ok()
            .filter(|gain| result == BetResult::Win && *gain > 0)
            .map(|gained| SiteEventDetail::PointsGain {
                points: PointsGainEvent {
                    reason: PointsGainReason::PredictionWon,
                    channel_id: placed.channel_id.clone(),
                    channel_login: placed.login.clone(),
                    gained,
                    balance: None,
                    milestone: None,
                    prediction_id: Some(event.id.clone()),
                },
            });
        let outcome = match result {
            BetResult::Win => SiteEventDetail::PredictionWon { prediction },
            BetResult::Lose => SiteEventDetail::PredictionLost { prediction },
            BetResult::Refund => SiteEventDetail::PredictionEnded { prediction },
        };
        // ! The balance read after it tells the gain itself: this line keeps
        // the result for the Journal and the curve, never a second `earned`.
        let mut line = self
            .emit(EventKind::PredictionResult, title)
            .context(EventContext {
                bet_result: Some(result),
                points_won: Some(points_won),
                staked: Some(placed.stake),
                odds: self.bet_placed(&event.id).and_then(|bet| bet.odds),
                outcome: Some(placed.outcome),
                ..EventContext::channel(login.to_owned())
            });

        line.site = std::iter::once(outcome).chain(gain).collect();

        self.publish(line);
    }

    pub(super) fn next_bet_at(&mut self) -> Option<tokio::time::Instant> {
        let pending = self.bets.pending.iter().map(|(_, _, at)| *at).min();
        let due = pending
            .into_iter()
            .chain(self.next_virtual_bet_at())
            .min()?;
        let wait = Duration::try_from(due.duration_since(self.context.clock.latest_now()))
            .unwrap_or(Duration::ZERO);

        Some(tokio::time::Instant::now() + wait)
    }

    // ! Due and closed are judged on the platform's clock, which stamped the
    // prediction: due at the latest it can be there, closed only once it surely
    // is. The history keeps the local time of the bet.
    pub(super) async fn place_due_bets(&mut self) {
        let now = Timestamp::now();
        let platform_now = self.context.clock.latest_now();

        self.place_virtual_bets(platform_now);

        let due: Vec<(PredictionEvent, String)> = self
            .bets
            .pending
            .iter()
            .filter(|(_, _, at)| *at <= platform_now)
            .map(|(event, login, _)| (event.clone(), login.clone()))
            .collect();

        self.bets.pending.retain(|(_, _, at)| *at > platform_now);

        for (event, login) in due {
            if self.context.clock.corrected_now() > event.closes_at() {
                self.bets.tried.insert(event.id.clone());
                self.told_at_close(&event, &login, true);

                continue;
            }

            let Some((strategy_id, settings, streamer_on)) = self
                .settings
                .channel_points
                .streamers
                .iter()
                .find(|s| s.login == login)
                .map(|s| {
                    let (id, settings) = self
                        .settings
                        .channel_points
                        .real_strategy(s)
                        .map(|strategy| (strategy.id.clone(), strategy.predictions.clone()))
                        .unwrap_or_default();
                    let settings = PredictionSettings {
                        enabled: self.settings.bets_on(s),
                        ..settings
                    };

                    (id, settings, s.enabled)
                })
            else {
                continue;
            };
            let balance = self
                .streamer_points
                .get(&login)
                .map(|p| p.balance)
                .unwrap_or(0);

            // ! A bet that waits for its conditions has its time once it goes.
            let waits = settings.enabled && settings.timing == BetTiming::WhenReady;

            if !waits {
                self.record_prediction(|store, account| {
                    store.record_prediction_bet_time(account, &event, now)
                });
            }

            self.read_betting_again(now);

            if self.bets.placed.contains_key(&event.id) || self.betting.has_bet(&event.id) {
                self.bets.tried.insert(event.id.clone());

                continue;
            }

            // ! Checked at the bet time, not when queued: a pause, the quiet
            // window or a streamer turned off since then spends nothing.
            if settings.enabled && (!streamer_on || !self.effectively_mining()) {
                self.bets.tried.insert(event.id.clone());
                self.keep_no_look(&login, &event, &settings, balance);
                self.no_bet(&event, &login, Skip::Paused, EventContext::default());

                continue;
            }

            // ! The channel points side's own exclusions (a category, a title
            // word, or an ignored campaign it streams) also keep its
            // predictions unbet: a live this account would not watch for
            // points is not bet on either.
            if self.channels_cache.get(&login).is_some_and(|channel| {
                scheduler::channel_points_excluded(
                    &self.settings,
                    self.campaigns.values(),
                    channel,
                    now,
                )
            }) {
                self.bets.tried.insert(event.id.clone());
                self.keep_no_look(&login, &event, &settings, balance);
                self.no_bet(&event, &login, Skip::Excluded, EventContext::default());

                continue;
            }

            let room = if settings.enabled {
                match self.bet_room(&event, &login, &settings) {
                    Ok(room) => room,
                    Err(skip) => {
                        self.bets.tried.insert(event.id.clone());
                        self.keep_no_look(&login, &event, &settings, balance);
                        self.no_bet(&event, &login, skip, EventContext::default());

                        continue;
                    }
                }
            } else {
                None
            };

            let seen_at = self
                .bets
                .polled_at
                .get(&login)
                .copied()
                .unwrap_or_else(tokio::time::Instant::now);
            let (verdict, checks) = self.decide_bet(&event, &settings, balance, room, seen_at);
            let last_look = verdict.is_final(&settings);

            self.keep_decision(&login, &event, &settings, &checks);

            let decision = match verdict {
                Verdict::Bet(decision) => decision,
                Verdict::TooFewBettors { bettors, minimum } => {
                    let context = EventContext {
                        count: Some(u32::try_from(bettors).unwrap_or(u32::MAX)),
                        required: Some(minimum),
                        ..EventContext::default()
                    };

                    if last_look {
                        self.bets.tried.insert(event.id.clone());
                        self.no_bet(&event, &login, Skip::TooFewBettors, context);
                    } else {
                        self.hold_bet(&event, &login, Skip::TooFewBettors, context);
                    }

                    continue;
                }
                // ! Any other reason is looked at again at the next read:
                // a balance, the odds or the sides can still change.
                Verdict::Pass(skip) => {
                    if skip == Skip::PredictionsOff {
                        self.bets.tried.insert(event.id.clone());
                    }

                    let context = match skip {
                        Skip::NotEnoughPoints => EventContext {
                            balance: Some(balance),
                            required: Some(settings.min_points),
                            ..EventContext::default()
                        },
                        Skip::StakeTooSmall => EventContext {
                            required: u32::try_from(MIN_PREDICTION_POINTS).ok(),
                            ..EventContext::default()
                        },
                        _ => EventContext::default(),
                    };

                    if waits || HELD_SKIPS.contains(&skip) {
                        self.hold_bet(&event, &login, skip, context);
                    } else {
                        self.no_bet(&event, &login, skip, context);
                    }

                    continue;
                }
            };

            self.bets.tried.insert(event.id.clone());
            self.held_bets.remove(&event.id);

            if waits {
                self.record_prediction(|store, account| {
                    store.record_prediction_bet_time(account, &event, now)
                });
            }

            if !self.stake_written(
                &event,
                &login,
                &strategy_id,
                &settings,
                &decision.outcome_id,
                decision.points,
            ) {
                self.context.own_bets.refused(&event.id, &self.id);
                self.no_bet(
                    &event,
                    &login,
                    Skip::LossCountUnread,
                    EventContext::default(),
                );

                continue;
            }

            match self
                .client
                .vote_prediction(&login, &decision.outcome_id, decision.points)
                .await
            {
                Ok(VoteOutcome::Placed) => {
                    let outcome = event
                        .outcomes
                        .get(decision.outcome_index)
                        .map(|o| o.title.clone())
                        .unwrap_or_default();

                    if let Some(points) = self.streamer_points.get_mut(&login) {
                        points.balance -= decision.points;
                    }

                    self.bets.placed.insert(
                        event.id.clone(),
                        PlacedBet {
                            stake: decision.points,
                            login: login.clone(),
                            channel_id: event.channel_id.clone(),
                            title: event.title.clone(),
                            outcome_id: decision.outcome_id.clone(),
                            outcome: outcome.clone(),
                        },
                    );
                    self.stake_confirmed(&event.id, decision.points);
                    self.record_prediction(|store, account| {
                        store.record_prediction_bet(
                            account,
                            &event.id,
                            &PredictionBet {
                                strategy: settings.strategy,
                                outcome_id: &decision.outcome_id,
                                reason: decision.pick.reason(),
                                stake: decision.points,
                            },
                        )
                    });

                    let reason = decision
                        .pick
                        .reason()
                        .map(|reason| format!(": {reason}"))
                        .unwrap_or_default();
                    let title = format!(
                        "Bet {} points on \"{outcome}\" ({}) for {login}{reason}",
                        decision.points, event.title
                    );
                    let site = SiteEventDetail::PredictionStarted {
                        prediction: SitePrediction {
                            id: event.id.clone(),
                            title: event.title.clone(),
                            channel_id: event.channel_id.clone(),
                            channel_login: login.clone(),
                            outcome: Some(outcome.clone()),
                            stake: u64::try_from(decision.points).ok(),
                            payout: None,
                            refunded: false,
                        },
                    };
                    let line = self
                        .emit(EventKind::PredictionPlaced, title)
                        .context(EventContext {
                            points: Some(decision.points),
                            outcome: Some(outcome),
                            odds: Some(predictions::odds_after(
                                &event,
                                decision.outcome_index,
                                decision.points,
                            )),
                            ..EventContext::channel(login.clone())
                        })
                        .site(site);

                    self.publish(line);
                }
                Ok(VoteOutcome::Refused(RefusalReason::NotEnoughPoints)) => {
                    tracing::debug!(account = %self.login, channel = %login, "bet refused: not enough points");
                    self.stake_refused(&event.id);
                    self.no_bet(
                        &event,
                        &login,
                        Skip::NotEnoughPoints,
                        EventContext {
                            balance: Some(balance),
                            required: Some(settings.min_points),
                            ..EventContext::default()
                        },
                    );
                }
                Ok(VoteOutcome::Refused(_)) => {
                    tracing::debug!(account = %self.login, channel = %login, "bet refused: already voted, or the prediction locked first");
                    self.stake_refused(&event.id);
                    self.no_bet(&event, &login, Skip::BetRefused, EventContext::default());
                }
                Err(error) => {
                    if surely_not_taken(&error) {
                        self.stake_refused(&event.id);
                    }

                    self.record_prediction(|store, account| {
                        store.record_prediction_skip(account, &event.id, Skip::BetFailed)
                    });
                    self.keep_no_bet(&event, &login, NoBet::plain(Skip::BetFailed));

                    let line = self
                        .emit(
                            EventKind::Error,
                            format!("Prediction on {login} failed: {error}"),
                        )
                        .context(EventContext {
                            notice: Some(Notice::BetFailed),
                            miner: Some(MinerKind::Points),
                            ..EventContext::channel(login.clone())
                        })
                        .detail(error.to_string());

                    self.publish(line);
                }
            }
        }
    }
}
