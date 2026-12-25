use super::*;
use miner_kit::predictions::{
    self, virtual_bets, Around, BetChannel, BetResult, DecisionCheck, LimitReached,
    PredictionDecision, PredictionEvent, PredictionSettings, Room, Skip, Unanswered, Verdict,
    VirtualStrategy,
};

// ! By listed channel, under its id and its name: a bet keeps the first, a list only the second.
struct LossLimits(HashMap<String, Option<u32>>);

// ! A channel taken off the list with a bet still open: counted, for the day it comes back.
const UNLISTED_LIMIT: Option<u32> = Some(u32::MAX);

impl LossLimits {
    fn of(&self, id: &str, login: &str) -> Option<u32> {
        self.0
            .get(id)
            .or_else(|| self.0.get(login))
            .copied()
            .unwrap_or(UNLISTED_LIMIT)
    }
}

fn strategies_of<'a>(streamers: &'a [StreamerSettings], login: &str) -> &'a [VirtualStrategy] {
    streamers
        .iter()
        .find(|streamer| streamer.login == login && streamer.enabled)
        .map_or(&[], |streamer| &streamer.virtual_strategies)
}

impl<T: KickApi> AccountMiner<T> {
    fn betting_error(
        &self,
        what: &'static str,
        channel: Option<&str>,
        error: impl std::fmt::Display,
    ) {
        tracing::warn!(account = %self.login, channel, %error, "{what}");
    }

    // ! Kick's number, which the bets are counted under: a channel's own `id` holds its slug.
    fn known_channel_id(&self, login: &str) -> Option<String> {
        self.channel_ids.get(login).map(u64::to_string)
    }

    pub(super) fn bet_loss(&self, streamer: &StreamerSettings) -> Option<predictions::BetLoss> {
        self.betting.loss(
            &streamer.login,
            self.known_channel_id(&streamer.login).as_deref(),
            &streamer.predictions,
        )
    }

    fn loss_limits(&self) -> LossLimits {
        let mut limits = HashMap::new();

        for streamer in &self.settings.channel_points.streamers {
            let limit = streamer.predictions.active_loss_limit();

            if let Some(id) = self.known_channel_id(&streamer.login) {
                limits.insert(id, limit);
            }

            limits.insert(streamer.login.clone(), limit);
        }

        LossLimits(limits)
    }

    // ! After a failed write: a bet the memory no longer knows must be known before anything is
    // judged by it.
    pub(super) fn read_betting_again(&mut self, now: Timestamp) {
        if !self.betting.is_unread() {
            return;
        }

        if let Err(error) = self.betting.read(&self.context.store, now) {
            self.betting_error("the betting counts could not be read", None, error);
        }
    }

    // ! At every pass, whatever the account does: the end of a prediction is missed while it is
    // paused, signed out, or no longer follows the channel.
    pub(super) fn close_forgotten_bets(&mut self, now: Timestamp) {
        let open = self
            .virtual_results
            .values()
            .flatten()
            .any(|result| result.open > 0);

        if open {
            match self.betting.give_back(&self.context.store, now) {
                Ok(true) => self.read_virtual_results(None),
                Ok(false) => {}
                Err(error) => self.betting_error(
                    "a forgotten virtual bet could not be given back",
                    None,
                    error,
                ),
            }
        }

        self.give_up_bets(None);
    }

    // ! At the start and at every change: a lowered limit stops a channel at once.
    pub(super) fn betting_settings_changed(&mut self) {
        let now = Timestamp::now();

        self.read_betting_again(now);

        let limits: Vec<(String, Option<String>, Option<u32>)> = self
            .settings
            .channel_points
            .streamers
            .iter()
            .map(|streamer| {
                (
                    streamer.login.clone(),
                    self.known_channel_id(&streamer.login),
                    streamer.predictions.active_loss_limit(),
                )
            })
            .collect();

        for (login, id, limit) in limits {
            match self
                .betting
                .judge_limit(&self.context.store, &login, id.as_deref(), limit, now)
            {
                Ok(reached) => self.publish_stopped(reached),
                Err(error) => {
                    self.betting_error("a loss limit could not be judged", Some(&login), error)
                }
            }
        }

        self.give_up_bets(None);

        if let Err(error) = virtual_bets::forget_removed(
            &self.context.store,
            &self.id,
            self.settings
                .channel_points
                .streamers
                .iter()
                .map(|streamer| {
                    (
                        streamer.login.as_str(),
                        streamer.virtual_strategies.as_slice(),
                    )
                }),
        ) {
            self.betting_error(
                "the bets of removed strategies could not be forgotten",
                None,
                error,
            );
        }

        self.read_virtual_results(None);
        self.watch_open_bets();
    }

    // ! A bet of before a restart is read to its result too, whatever was turned off since.
    fn watch_open_bets(&mut self) {
        let tried = self
            .virtual_results
            .iter()
            .filter(|(_, results)| results.iter().any(|result| result.open > 0))
            .map(|(login, _)| login.as_str());

        self.bets
            .watch(self.betting.awaited_channels().chain(tried));
    }

    fn publish_stopped(&mut self, reached: Option<LimitReached>) {
        let Some(LimitReached { channel, lost }) = reached else {
            return;
        };
        let event = self
            .emit(
                EventKind::BettingStopped,
                format!("Betting stopped on {channel}: its bets have lost {lost} points"),
            )
            .context(EventContext {
                points: Some(lost),
                ..EventContext::channel(&channel)
            });

        self.publish(event);
    }

    // ! A result that can no longer come counts as lost, and the Journal says so.
    pub(super) fn give_up_bets(&mut self, latest: Option<&PredictionEvent>) {
        let limits = self.loss_limits();

        match self.betting.give_up(
            &self.context.store,
            latest,
            |id, login| limits.of(id, login),
            Timestamp::now(),
        ) {
            Ok((unanswered, reached)) => {
                for Unanswered { channel, stake } in unanswered {
                    let event = self
                        .emit(
                            EventKind::PredictionResult,
                            format!("No result came for a bet on {channel}: {stake} points count as lost"),
                        )
                        .context(EventContext {
                            staked: Some(stake),
                            ..EventContext::channel(&channel)
                        });

                    self.publish(event);
                }

                self.publish_stopped(reached);
            }
            Err(error) => {
                self.betting_error("a bet without a result could not be counted", None, error)
            }
        }
    }

    // ! The most a bet may lose there now, or why none goes.
    pub(super) fn bet_room(
        &mut self,
        event: &PredictionEvent,
        login: &str,
        settings: &PredictionSettings,
    ) -> std::result::Result<Option<i64>, Skip> {
        let channel = BetChannel {
            id: &event.channel_id,
            login,
        };

        match self.betting.room(channel, settings) {
            Room::Free => Ok(None),
            Room::Left(left) => Ok(Some(left)),
            Room::Closed => Err(Skip::LossLimit),
            Room::Unread => Err(Skip::LossCountUnread),
            Room::Reached => {
                match self
                    .betting
                    .stop(&self.context.store, channel, Timestamp::now())
                {
                    Ok(reached) => self.publish_stopped(Some(reached)),
                    Err(error) => self.betting_error(
                        "a channel's stop could not be written",
                        Some(login),
                        error,
                    ),
                }

                Err(Skip::LossLimit)
            }
        }
    }

    // ! False when a limit counts on a stake that could not be written: that bet does not go.
    pub(super) fn stake_written(
        &mut self,
        event: &PredictionEvent,
        login: &str,
        settings: &PredictionSettings,
        outcome_id: &str,
        stake: i64,
    ) -> bool {
        let written = self.betting.placing(
            &self.context.store,
            &event.id,
            BetChannel {
                id: &event.channel_id,
                login,
            },
            outcome_id,
            stake,
            self.context.clock.corrected_now(),
        );

        match written {
            Ok(()) => true,
            Err(error) => {
                self.betting_error("a stake could not be written", Some(login), error);

                settings.active_loss_limit().is_none()
            }
        }
    }

    pub(super) fn stake_confirmed(&mut self, event_id: &str, stake: i64) {
        if let Err(error) = self.betting.confirmed(&self.context.store, event_id, stake) {
            self.betting_error("a placed stake could not be confirmed", None, error);
        }
    }

    pub(super) fn stake_never_placed(&mut self, event_id: &str) {
        if let Err(error) = self.betting.never_placed(&self.context.store, event_id) {
            self.betting_error("a refused stake could not be taken back", None, error);
        }
    }

    pub(super) fn stake_refused(&mut self, event_id: &str) {
        self.context.own_bets.refused(event_id, &self.id);

        if let Err(error) = self.betting.refused(&self.context.store, event_id) {
            self.betting_error("a stake never placed could not be taken back", None, error);
        }
    }

    pub(super) fn count_end(&mut self, event: &PredictionEvent) {
        let limits = self.loss_limits();

        match self.betting.ended(
            &self.context.store,
            event,
            |id, login| limits.of(id, login),
            Timestamp::now(),
        ) {
            Ok(reached) => self.publish_stopped(reached),
            Err(error) => self.betting_error("the end of a bet could not be counted", None, error),
        }
    }

    // ! Read from the bets only when one of them changes: a snapshot takes them as they are.
    fn read_virtual_results(&mut self, channel: Option<&str>) {
        for streamer in &self.settings.channel_points.streamers {
            if channel.is_some_and(|channel| channel != streamer.login) {
                continue;
            }

            if streamer.virtual_strategies.is_empty() {
                self.virtual_results.remove(&streamer.login);

                continue;
            }

            match virtual_bets::virtual_results(
                &self.context.store,
                &self.id,
                &streamer.login,
                &streamer.virtual_strategies,
            ) {
                Ok(mut results) => {
                    for result in &mut results {
                        result.last_skip =
                            self.betting.virtual_bets().last_skip(&result.strategy_id);
                    }

                    self.virtual_results.insert(streamer.login.clone(), results);
                }
                Err(error) => {
                    tracing::warn!(account = %self.login, %error, "the virtual strategies could not be read")
                }
            }
        }
    }

    // ! Beside the real bets, on the same words from the platform: none on a channel read only to
    // settle its bets after its stream ended.
    pub(super) fn virtual_seen(&mut self, login: &str, event: &PredictionEvent) {
        let strategies = strategies_of(&self.settings.channel_points.streamers, login);

        if strategies.is_empty()
            || (event.status == predictions::event::ACTIVE && !self.is_live(login))
        {
            return;
        }

        let (account, bets) = self.betting.virtual_desk();

        match bets.seen(
            &self.context.store,
            account,
            login,
            strategies,
            event,
            self.context.clock.latest_now(),
        ) {
            Ok(true) => self.read_virtual_results(Some(login)),
            Ok(false) => {}
            Err(error) => self.betting_error(
                "a prediction could not be told to the virtual strategies",
                Some(login),
                error,
            ),
        }
    }

    // ! Where no real bet would go now, no virtual one does.
    fn closed_to_virtual(&self) -> HashMap<String, Skip> {
        let mining = self.effectively_mining();
        let now = Timestamp::now();
        let closed = |login: &str| {
            if !mining {
                return Some(Skip::Paused);
            }

            if !self.settings.farms_points() {
                return Some(Skip::PredictionsOff);
            }

            self.channels_cache
                .get(login)
                .is_some_and(|channel| {
                    scheduler::channel_points_excluded(
                        &self.settings,
                        self.campaigns.values(),
                        channel,
                        now,
                    )
                })
                .then_some(Skip::Excluded)
        };

        self.betting
            .virtual_bets()
            .channels()
            .filter_map(|login| closed(login).map(|skip| (login.to_owned(), skip)))
            .collect()
    }

    pub(super) fn next_virtual_bet_at(&self) -> Option<Timestamp> {
        let streamers = &self.settings.channel_points.streamers;

        self.betting
            .virtual_bets()
            .next_at(|login| strategies_of(streamers, login))
    }

    // ! `now`: the platform's own time, which stamped the predictions.
    pub(super) fn place_virtual_bets(&mut self, now: Timestamp) {
        if self.next_virtual_bet_at().is_none_or(|at| at > now) {
            return;
        }

        let closed = self.closed_to_virtual();
        let streamers = &self.settings.channel_points.streamers;
        let results = &self.virtual_results;
        let (account, bets) = self.betting.virtual_desk();
        let changed = bets.place_due(
            &self.context.store,
            account,
            |login| strategies_of(streamers, login),
            |login| closed.get(login).copied(),
            |login, strategy| {
                results
                    .get(login)
                    .and_then(|results| results.iter().find(|one| one.strategy_id == strategy.id))
                    .map_or(i64::from(strategy.balance), |result| result.balance)
            },
            now,
        );

        match changed {
            Ok(channels) => {
                for channel in channels {
                    self.read_virtual_results(Some(&channel));
                }
            }
            Err(error) => {
                self.betting_error("the virtual bets could not be placed", None, error);
                self.read_virtual_results(None);
            }
        }
    }

    pub(super) fn restart_virtual_strategy(
        &mut self,
        login: &str,
        strategy_id: &str,
    ) -> Result<()> {
        virtual_bets::restart_virtual(&self.context.store, &self.id, login, strategy_id)?;
        self.read_virtual_results(Some(login));

        Ok(())
    }

    pub(super) fn count_result(&mut self, event_id: &str, result: BetResult, payout: i64) {
        let limits = self.loss_limits();

        match self.betting.settled(
            &self.context.store,
            event_id,
            result,
            payout,
            |id, login| limits.of(id, login),
            Timestamp::now(),
        ) {
            Ok(reached) => self.publish_stopped(reached),
            Err(error) => {
                self.betting_error("the result of a bet could not be counted", None, error)
            }
        }
    }

    // ! The other accounts of the app are counted in the odds of this one's bet. The checks kept
    // with it are made on the same numbers.
    pub(super) fn decide_bet(
        &self,
        event: &PredictionEvent,
        settings: &PredictionSettings,
        balance: i64,
        room: Option<i64>,
        seen_at: tokio::time::Instant,
    ) -> (Verdict, Vec<DecisionCheck>) {
        let mut checks = Vec::new();
        let verdict = self
            .context
            .own_bets
            .deciding(&event.id, &self.id, seen_at, |own| {
                let around = Around { room, own };

                if self.decision_kept(settings) {
                    checks = predictions::checks(event, settings, balance, around);
                }

                predictions::decide(event, settings, balance, around)
            });

        (verdict, checks)
    }

    pub(super) fn resume_betting(&mut self, login: &str) -> Result<()> {
        let id = self.known_channel_id(login);

        Ok(self
            .betting
            .resume(&self.context.store, login, id.as_deref())?)
    }

    fn live_category(&self, login: &str) -> Option<&str> {
        self.channels_cache
            .get(login)?
            .category
            .as_ref()
            .map(|category| category.name.as_str())
    }

    fn details_kept(&self) -> bool {
        self.settings.channel_points.prediction_history
            && self.settings.channel_points.prediction_details
    }

    fn decision_kept(&self, settings: &PredictionSettings) -> bool {
        settings.enabled && self.details_kept()
    }

    pub(super) fn keep_snapshot(&self, login: &str, event: &PredictionEvent) {
        if !self.details_kept() {
            return;
        }

        let category = self.live_category(login);

        self.record_prediction(|store, account| {
            Ok(predictions::store::record_snapshot(
                store,
                account,
                event,
                category,
                Timestamp::now(),
            )?)
        });
    }

    // ! Where the account did not even look at the bet: the checks on the platform's numbers alone.
    pub(super) fn keep_no_look(
        &self,
        login: &str,
        event: &PredictionEvent,
        settings: &PredictionSettings,
        balance: i64,
    ) {
        if self.decision_kept(settings) {
            let checks = predictions::checks(event, settings, balance, Around::default());

            self.keep_decision(login, event, settings, &checks);
        }
    }

    pub(super) fn keep_decision(
        &self,
        login: &str,
        event: &PredictionEvent,
        settings: &PredictionSettings,
        checks: &[DecisionCheck],
    ) {
        if !self.decision_kept(settings) {
            return;
        }

        let category = self.live_category(login);

        self.record_prediction(|store, account| {
            Ok(predictions::store::record_decision(
                store,
                account,
                &event.id,
                &PredictionDecision {
                    category,
                    planned_at: predictions::bet_time(event, settings),
                    decided_at: Timestamp::now(),
                    settings,
                    checks,
                },
            )?)
        });
    }

    // ! The balance as it stands when the result comes, and the one its credit then gives: a lost
    // bet brings none.
    pub(super) fn keep_result_balance(&mut self, login: &str, event_id: &str, result: BetResult) {
        if !self.details_kept() {
            return;
        }

        let Some(before) = self.streamer_points.get(login).map(|points| points.balance) else {
            return;
        };
        let after = (result == BetResult::Lose).then_some(before);

        self.record_prediction(|store, account| {
            Ok(predictions::store::record_balances(
                store,
                account,
                event_id,
                Some(before),
                after,
            )?)
        });

        if after.is_none() {
            self.betting.await_credit(login, event_id);
        }
    }

    pub(super) fn keep_credited_balance(&mut self, login: &str) {
        let Some(event_id) = self.betting.credited(login) else {
            return;
        };
        let after = self.streamer_points.get(login).map(|points| points.balance);

        self.record_prediction(|store, account| {
            Ok(predictions::store::record_balances(
                store, account, &event_id, None, after,
            )?)
        });
    }
}
