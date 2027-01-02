use super::*;
use crate::config::ChannelPointsSettings;
use miner_kit::predictions::{
    self, bets, virtual_strategies, Around, BetChannel, BetResult, BetStrategy, DecisionCheck,
    LimitReached, NoBet, Placing, PredictionDecision, PredictionEvent, PredictionSettings, Room,
    Skip, Unanswered, Verdict,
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

// ! The ones that try virtual points on that channel, while it is on.
fn virtual_of<'a>(points: &'a ChannelPointsSettings, login: &str) -> Vec<&'a BetStrategy> {
    points
        .streamers
        .iter()
        .find(|streamer| streamer.login == login && streamer.enabled)
        .map_or_else(Vec::new, |streamer| {
            virtual_strategies(&points.strategies, &streamer.strategies)
        })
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
            &self
                .settings
                .channel_points
                .real_strategy(streamer)?
                .predictions,
        )
    }

    fn loss_limit(&self, streamer: &StreamerSettings) -> Option<u32> {
        self.settings
            .channel_points
            .real_strategy(streamer)?
            .predictions
            .active_loss_limit()
    }

    fn loss_limits(&self) -> LossLimits {
        let mut limits = HashMap::new();

        for streamer in &self.settings.channel_points.streamers {
            let limit = self.loss_limit(streamer);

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
            .strategy_results
            .iter()
            .any(|result| !result.real && result.open > 0);

        if open {
            match self.betting.give_back(&self.context.store, now) {
                Ok(true) => self.read_results(None),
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
                    self.loss_limit(streamer),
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

        if let Err(error) = bets::forget_removed(
            &self.context.store,
            &self.id,
            &self.settings.channel_points.strategies,
        ) {
            self.betting_error(
                "the bets of removed strategies could not be forgotten",
                None,
                error,
            );
        }

        self.read_results(None);
        self.watch_open_bets();
    }

    // ! A bet of before a restart is read to its result too, whatever was turned off since.
    fn watch_open_bets(&mut self) {
        let tried =
            bets::open_virtual_channels(&self.context.store, &self.id).unwrap_or_else(|error| {
                self.betting_error("the open virtual bets could not be read", None, error);

                Vec::new()
            });

        self.bets.watch(
            self.betting
                .awaited_channels()
                .chain(tried.iter().map(String::as_str)),
        );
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
                let gone = !unanswered.is_empty();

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

                if gone {
                    self.read_results(None);
                }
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
        strategy_id: &str,
        settings: &PredictionSettings,
        outcome_id: &str,
        stake: i64,
    ) -> bool {
        let written = self.betting.placing(
            &self.context.store,
            &Placing {
                strategy_id,
                event,
                login,
                outcome_id,
                stake,
                settings,
            },
            self.context.clock.corrected_now(),
        );

        match written {
            Ok(()) => {
                self.real_bet_changed(Some(strategy_id.to_owned()));

                true
            }
            Err(error) => {
                self.betting_error("a stake could not be written", Some(login), error);

                settings.active_loss_limit().is_none()
            }
        }
    }

    // ! Why the strategy that bets on that channel let a prediction go, for its own history.
    pub(super) fn keep_no_bet(&self, event: &PredictionEvent, login: &str, why: NoBet) {
        let points = &self.settings.channel_points;
        let strategy = points
            .streamers
            .iter()
            .find(|streamer| streamer.login == login)
            .and_then(|streamer| points.real_strategy(streamer))
            .filter(|_| why.skip != Skip::PredictionsOff);

        let Some(strategy) = strategy else {
            return;
        };
        let let_go = bets::LetGo {
            strategy_id: &strategy.id,
            real: true,
            channel: login,
            event,
            why,
            settings: &strategy.predictions,
        };

        if let Err(error) = self
            .context
            .store
            .record_no_bet(&self.id, &let_go, Timestamp::now())
        {
            self.betting_error("a prediction let go could not be kept", Some(login), error);
        }
    }

    pub(super) fn stake_confirmed(&mut self, event_id: &str, stake: i64) {
        if let Err(error) = self.betting.confirmed(&self.context.store, event_id, stake) {
            self.betting_error("a placed stake could not be confirmed", None, error);
        }
    }

    pub(super) fn stake_never_placed(&mut self, event_id: &str) {
        let strategy = self.betting_strategy(event_id);

        if let Err(error) = self.betting.never_placed(&self.context.store, event_id) {
            self.betting_error("a stake never placed could not be taken back", None, error);
        }

        self.real_bet_changed(strategy);
    }

    pub(super) fn stake_refused(&mut self, event_id: &str) {
        let strategy = self.betting_strategy(event_id);

        self.context.own_bets.refused(event_id, &self.id);

        if let Err(error) = self.betting.refused(&self.context.store, event_id) {
            self.betting_error("a refused stake could not be taken back", None, error);
        }

        self.real_bet_changed(strategy);
    }

    pub(super) fn count_end(&mut self, event: &PredictionEvent) {
        let limits = self.loss_limits();
        let strategy = self.betting_strategy(&event.id);

        match self.betting.ended(
            &self.context.store,
            event,
            |id, login| limits.of(id, login),
            Timestamp::now(),
        ) {
            Ok(reached) => self.publish_stopped(reached),
            Err(error) => self.betting_error("the end of a bet could not be counted", None, error),
        }

        self.real_bet_changed(strategy);
    }

    // ! Read from the bets only when one of them changes: a snapshot takes them as they are. `only`:
    // the strategies whose bets did, all of them without it.
    fn read_results(&mut self, only: Option<&[String]>) {
        let strategies = &self.settings.channel_points.strategies;
        let changed = |id: &String| only.is_none_or(|only| only.contains(id));

        match bets::strategy_results(
            &self.context.store,
            &self.id,
            strategies.iter().filter(|strategy| changed(&strategy.id)),
        ) {
            Ok(results) => {
                self.strategy_results
                    .retain(|result| !changed(&result.strategy_id));
                self.strategy_results.extend(results);
            }
            Err(error) => self.betting_error(
                "the results of the strategies could not be read",
                None,
                error,
            ),
        }
    }

    // ! `strategy`: the one whose real bet was placed, taken back or settled.
    fn real_bet_changed(&mut self, strategy: Option<String>) {
        if let Some(strategy) = strategy {
            self.read_results(Some(&[strategy]));
        }
    }

    // ! The bet as it was placed, even before a restart; none for one the app did not place.
    pub(super) fn bet_placed(&self, event_id: &str) -> Option<bets::PlacedBet> {
        bets::placed_bet(&self.context.store, &self.id, event_id).unwrap_or_else(|error| {
            self.betting_error("a placed bet could not be read", None, error);

            None
        })
    }

    fn betting_strategy(&self, event_id: &str) -> Option<String> {
        self.betting.strategy_of(event_id).map(str::to_owned)
    }

    // ! Beside the real bets, on the same words from the platform: none on a channel read only to
    // settle its bets after its stream ended.
    pub(super) fn virtual_seen(&mut self, login: &str, event: &PredictionEvent) {
        let strategies = virtual_of(&self.settings.channel_points, login);

        if event.status == predictions::event::ACTIVE && !self.is_live(login) {
            return;
        }

        let (account, bets) = self.betting.virtual_desk();

        match bets.seen(
            &self.context.store,
            account,
            login,
            &strategies,
            event,
            self.context.clock.latest_now(),
        ) {
            Ok(settled) if settled.is_empty() => {}
            Ok(settled) => self.read_results(Some(&settled)),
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
        let points = &self.settings.channel_points;

        self.betting
            .virtual_bets()
            .next_at(|login| virtual_of(points, login))
    }

    // ! `now`: the platform's own time, which stamped the predictions.
    pub(super) fn place_virtual_bets(&mut self, now: Timestamp) {
        if self.next_virtual_bet_at().is_none_or(|at| at > now) {
            return;
        }

        let closed = self.closed_to_virtual();
        let points = &self.settings.channel_points;
        let results = &self.strategy_results;
        let (account, bets) = self.betting.virtual_desk();
        let placed = bets.place_due(
            &self.context.store,
            account,
            |login| virtual_of(points, login),
            |login| closed.get(login).copied(),
            |login, strategy| {
                results
                    .iter()
                    .find(|one| !one.real && one.strategy_id == strategy.id)
                    .and_then(|result| result.balances.iter().find(|one| one.channel == login))
                    .map_or(i64::from(strategy.balance), |held| held.balance)
            },
            now,
        );

        match placed {
            Ok(strategies) if strategies.is_empty() => {}
            Ok(strategies) => {
                self.read_results(Some(&strategies.into_iter().collect::<Vec<_>>()));
            }
            Err(error) => {
                self.betting_error("the virtual bets could not be placed", None, error);
                self.read_results(None);
            }
        }
    }

    pub(super) fn restart_virtual_strategy(&mut self, strategy_id: &str) -> Result<()> {
        bets::restart_virtual(&self.context.store, &self.id, strategy_id)?;
        self.read_results(Some(&[strategy_id.to_owned()]));

        Ok(())
    }

    pub(super) fn count_result(&mut self, event_id: &str, result: BetResult, payout: i64) {
        let limits = self.loss_limits();
        let strategy = self.betting_strategy(event_id);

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

        self.real_bet_changed(strategy);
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

    // ! The prediction history takes that channel's predictions: every one of the list but those that
    // say no. Whatever else is written of a prediction follows its own line, and is nothing without.
    pub(super) fn records(&self, login: &str) -> bool {
        let points = &self.settings.channel_points;

        points
            .streamers
            .iter()
            .any(|streamer| streamer.login == login && points.records_predictions(streamer))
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
