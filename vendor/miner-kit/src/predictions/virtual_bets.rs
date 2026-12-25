// ! Virtual strategies: the user's settings tried on the channel's real predictions with points that
// do not exist. This module is given predictions and a database, never a client: it has no way to
// spend a real point.

use std::collections::{HashMap, HashSet};

use jiff::{SignedDuration, Timestamp};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::decision::{bet_time, decide, odds_after, Around, Skip, Verdict, MIN_PREDICTION_POINTS};
use super::event::{PredictionEvent, ACTIVE, CANCELED};
use super::history::BetResult;
use super::settings::PredictionSettings;
use crate::sql::{Database, DatabaseError};

pub const VIRTUAL_STRATEGIES_MAX: usize = 5;
pub const VIRTUAL_NAME_MAX_LENGTH: usize = 40;
pub const VIRTUAL_ID_MAX_LENGTH: usize = 40;
pub const VIRTUAL_BALANCE_MIN: u32 = 100;
pub const VIRTUAL_BALANCE_MAX: u32 = 100_000_000;
pub const VIRTUAL_BALANCE_DEFAULT: u32 = 100_000;

// ! A result never told (the app was closed, the channel ended its stream) gives the stake back.
const FORGOTTEN_AFTER: SignedDuration = SignedDuration::from_hours(24);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "VirtualStrategyType"))]
pub struct VirtualStrategy {
    pub id: String,
    pub name: String,
    // ! The points it starts with.
    pub balance: u32,
    // ! `enabled` is the strategy's own switch.
    pub predictions: PredictionSettings,
}

impl VirtualStrategy {
    fn invalid_field(&self) -> Option<&'static str> {
        let name = self.name.trim().chars().count();

        if self.id.is_empty() || self.id.len() > VIRTUAL_ID_MAX_LENGTH {
            Some("virtual_strategies.id")
        } else if name == 0 || name > VIRTUAL_NAME_MAX_LENGTH {
            Some("virtual_strategies.name")
        } else if !(VIRTUAL_BALANCE_MIN..=VIRTUAL_BALANCE_MAX).contains(&self.balance) {
            Some("virtual_strategies.balance")
        } else if self.predictions.active_loss_limit().is_some() {
            // ! Its own balance is its limit: a stop would need the user to lift it.
            Some("virtual_strategies.loss_limit")
        } else {
            self.predictions.invalid_field()
        }
    }
}

// ! The first field out of its range among a channel's strategies.
pub fn invalid_strategies(strategies: &[VirtualStrategy]) -> Option<&'static str> {
    let ids: HashSet<&str> = strategies.iter().map(|one| one.id.as_str()).collect();

    if strategies.len() > VIRTUAL_STRATEGIES_MAX || ids.len() < strategies.len() {
        return Some("virtual_strategies");
    }

    strategies.iter().find_map(VirtualStrategy::invalid_field)
}

// ! An id names one strategy in the whole account: the bets of a renamed channel follow it.
pub fn repeated_strategy<'a>(
    channels: impl Iterator<Item = &'a [VirtualStrategy]>,
) -> Option<&'static str> {
    let mut ids = HashSet::new();

    channels
        .flatten()
        .any(|strategy| !ids.insert(strategy.id.as_str()))
        .then_some("virtual_strategies")
}

// ! What a stake is worth at the close, itself added to the pool the platform tells: the real pool
// never held it.
pub fn virtual_payout(event: &PredictionEvent, outcome_id: &str, stake: i64) -> (BetResult, i64) {
    payout(event, outcome_id, stake, stake)
}

// ! `beside`: what the pool the platform tells does not hold of the stake.
pub fn payout(
    event: &PredictionEvent,
    outcome_id: &str,
    stake: i64,
    beside: i64,
) -> (BetResult, i64) {
    match event.winning_outcome_id.as_deref() {
        _ if event.status == CANCELED => (BetResult::Refund, stake),
        Some(winner) if winner == outcome_id => {
            let odds = event
                .outcomes
                .iter()
                .position(|o| o.id == outcome_id)
                .map_or(1.0, |index| odds_after(event, index, beside));

            (BetResult::Win, (stake as f64 * odds).floor() as i64)
        }
        _ => (BetResult::Lose, 0),
    }
}

// ! Why the last prediction it looked at has no bet, with the numbers that reason names.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "VirtualSkipType"))]
pub struct VirtualSkip {
    pub skip: Skip,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub balance: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub required: Option<u32>,
}

impl VirtualSkip {
    fn plain(skip: Skip) -> Self {
        Self {
            skip,
            balance: None,
            count: None,
            required: None,
        }
    }

    fn of(verdict: &Verdict, settings: &PredictionSettings, balance: i64) -> Option<Self> {
        match verdict {
            Verdict::Bet(_) => None,
            Verdict::TooFewBettors { bettors, minimum } => Some(Self {
                count: Some(*bettors),
                required: Some(*minimum),
                ..Self::plain(Skip::TooFewBettors)
            }),
            Verdict::Pass(Skip::NotEnoughPoints) => Some(Self {
                balance: Some(balance),
                required: Some(settings.min_points),
                ..Self::plain(Skip::NotEnoughPoints)
            }),
            Verdict::Pass(Skip::StakeTooSmall) => Some(Self {
                required: u32::try_from(MIN_PREDICTION_POINTS).ok(),
                ..Self::plain(Skip::StakeTooSmall)
            }),
            Verdict::Pass(skip) => Some(Self::plain(*skip)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "VirtualResultType"))]
pub struct VirtualResult {
    pub strategy_id: String,
    pub balance: i64,
    pub bets: u32,
    pub won: u32,
    pub lost: u32,
    pub refunded: u32,
    pub open: u32,
    pub staked: i64,
    pub net: i64,
    // ! The deepest fall from a highest balance, in points and in percent of it.
    pub drawdown: i64,
    pub drawdown_percent: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub last_skip: Option<VirtualSkip>,
}

struct Settled {
    stake: i64,
    result: Option<BetResult>,
    payout: i64,
}

fn summed(strategy: &VirtualStrategy, bets: &[Settled]) -> VirtualResult {
    let start = i64::from(strategy.balance);
    let mut result = VirtualResult {
        strategy_id: strategy.id.clone(),
        balance: start,
        bets: 0,
        won: 0,
        lost: 0,
        refunded: 0,
        open: 0,
        staked: 0,
        net: 0,
        drawdown: 0,
        drawdown_percent: 0.0,
        last_skip: None,
    };
    let mut peak = start;
    let mut held = 0;

    for bet in bets {
        result.bets += 1;

        match bet.result {
            None => {
                result.open += 1;
                held += bet.stake;

                continue;
            }
            Some(BetResult::Win) => result.won += 1,
            Some(BetResult::Lose) => result.lost += 1,
            // ! Given back: it says nothing of the strategy.
            Some(BetResult::Refund) => {
                result.refunded += 1;

                continue;
            }
        }

        result.staked += bet.stake;
        result.net += bet.payout - bet.stake;

        let now = start + result.net;

        peak = peak.max(now);

        if peak - now > result.drawdown {
            result.drawdown = peak - now;
            result.drawdown_percent = (peak - now) as f64 * 100.0 / peak as f64;
        }
    }

    result.balance = start + result.net - held;

    result
}

fn bets_of(
    database: &impl Database,
    account_id: &str,
    channel: &str,
    strategy_id: &str,
) -> Result<Vec<Settled>, DatabaseError> {
    let connection = database.connection();
    let mut statement = connection.prepare_cached(
        "SELECT stake, result, payout FROM virtual_bet
         WHERE account_id = ?1 AND channel = ?2 AND strategy_id = ?3
         ORDER BY settled_at IS NULL, settled_at, placed_at",
    )?;
    let bets = statement
        .query_map(params![account_id, channel, strategy_id], |row| {
            Ok(Settled {
                stake: row.get(0)?,
                result: row
                    .get::<_, Option<String>>(1)?
                    .map(|result| BetResult::from_name(&result)),
                payout: row.get::<_, Option<i64>>(2)?.unwrap_or_default(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;

    Ok(bets)
}

pub fn virtual_results(
    database: &impl Database,
    account_id: &str,
    channel: &str,
    strategies: &[VirtualStrategy],
) -> Result<Vec<VirtualResult>, DatabaseError> {
    strategies
        .iter()
        .map(|strategy| {
            Ok(summed(
                strategy,
                &bets_of(database, account_id, channel, &strategy.id)?,
            ))
        })
        .collect()
}

// ! « Start again »: its bets are forgotten, open ones too.
pub fn restart_virtual(
    database: &impl Database,
    account_id: &str,
    channel: &str,
    strategy_id: &str,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "DELETE FROM virtual_bet WHERE account_id = ?1 AND channel = ?2 AND strategy_id = ?3",
        params![account_id, channel, strategy_id],
    )?;

    Ok(())
}

// ! A strategy or a channel taken out of the settings leaves nothing behind.
pub fn forget_removed<'a>(
    database: &impl Database,
    account_id: &str,
    kept: impl Iterator<Item = (&'a str, &'a [VirtualStrategy])>,
) -> Result<(), DatabaseError> {
    let mut channels = Vec::new();
    let mut ids = Vec::new();
    let mut strategies_kept = Vec::new();

    for (channel, strategies) in kept {
        channels.push(channel);

        for strategy in strategies {
            ids.push((channel, strategy.id.as_str()));
            strategies_kept.push(format!("{channel}/{}", strategy.id));
        }
    }

    let channels = serde_json::Value::from(channels).to_string();
    let connection = database.connection();

    // ! A channel renamed in the list: its strategies' bets follow it.
    for (channel, id) in ids {
        connection.execute(
            "UPDATE OR IGNORE virtual_bet SET channel = ?2
             WHERE account_id = ?1 AND strategy_id = ?3
               AND channel NOT IN (SELECT value FROM json_each(?4))",
            params![account_id, channel, id, channels],
        )?;
    }

    connection.execute(
        "DELETE FROM virtual_bet WHERE account_id = ?1
           AND channel || '/' || strategy_id NOT IN (SELECT value FROM json_each(?2))",
        params![
            account_id,
            serde_json::Value::from(strategies_kept).to_string()
        ],
    )?;

    Ok(())
}

struct Open {
    event: PredictionEvent,
    channel: String,
    // ! Bet, or given up for good.
    decided: HashSet<String>,
    // ! Without a bet as the prediction stands: looked at again once it changes.
    waiting: HashSet<String>,
    // ! Whose bet time came while the prediction took bets.
    looked_at: HashSet<String>,
}

impl Open {
    fn looks_at(&self, strategy: &VirtualStrategy) -> bool {
        strategy.predictions.enabled
            && !self.decided.contains(&strategy.id)
            && !self.waiting.contains(&strategy.id)
    }

    // ! Closed before their bet time, as a real bet says it. True when one of them has that to tell.
    fn missed(
        &self,
        strategies: &[VirtualStrategy],
        last_skips: &mut HashMap<String, VirtualSkip>,
    ) -> bool {
        let mut told = false;

        for strategy in strategies {
            if strategy.predictions.enabled && !self.looked_at.contains(&strategy.id) {
                last_skips.insert(
                    strategy.id.clone(),
                    VirtualSkip::plain(Skip::ClosedBeforeBetTime),
                );
                told = true;
            }
        }

        told
    }
}

// ! An account's virtual strategies at work: fed every prediction its real bets are, and settled
// from the same final word.
#[derive(Default)]
pub struct VirtualBets {
    open: HashMap<String, Open>,
    // ! By strategy, since the app started.
    last_skips: HashMap<String, VirtualSkip>,
}

impl VirtualBets {
    // ! A prediction heard of again at `now`, the platform's time: kept while it takes bets, settled
    // once it has ended. True when one of the channel's strategies has something new to show.
    pub fn seen(
        &mut self,
        database: &impl Database,
        account_id: &str,
        channel: &str,
        strategies: &[VirtualStrategy],
        event: &PredictionEvent,
        now: Timestamp,
    ) -> Result<bool, DatabaseError> {
        if event.status == ACTIVE {
            if let Some(open) = self.open.get_mut(&event.id) {
                open.event = event.clone();
                channel.clone_into(&mut open.channel);
                open.waiting.clear();
            } else if now <= event.closes_at() {
                // ! Past its close the platform may still call it open: what each strategy did with
                // it is already let go, and nothing more can be bet.
                self.open.insert(
                    event.id.clone(),
                    Open {
                        event: event.clone(),
                        channel: channel.to_owned(),
                        decided: HashSet::new(),
                        waiting: HashSet::new(),
                        looked_at: HashSet::new(),
                    },
                );
            }

            return Ok(false);
        }

        let missed = self
            .open
            .remove(&event.id)
            .is_some_and(|open| open.missed(strategies, &mut self.last_skips));

        if event.ended() {
            settle(database, account_id, event, now)?;
        }

        Ok(missed || event.ended())
    }

    // ! The first moment one of them has to be looked at.
    pub fn next_at<'a>(
        &self,
        strategies: impl Fn(&str) -> &'a [VirtualStrategy],
    ) -> Option<Timestamp> {
        self.open
            .values()
            .flat_map(|open| {
                strategies(&open.channel)
                    .iter()
                    .filter(|one| open.looks_at(one))
                    .map(|one| bet_time(&open.event, &one.predictions))
            })
            .min()
    }

    pub fn last_skip(&self, strategy_id: &str) -> Option<VirtualSkip> {
        self.last_skips.get(strategy_id).copied()
    }

    pub fn channels(&self) -> impl Iterator<Item = &str> {
        self.open.values().map(|open| open.channel.as_str())
    }

    // ! Bets of every strategy due at `now`, the platform's time, and the channels where something
    // changed. One that cannot bet yet, or whose channel is `closed` to bets, is looked at again
    // when the prediction next changes, as a real bet is.
    pub fn place_due<'a>(
        &mut self,
        database: &impl Database,
        account_id: &str,
        strategies: impl Fn(&str) -> &'a [VirtualStrategy],
        closed: impl Fn(&str) -> Option<Skip>,
        balance_of: impl Fn(&str, &VirtualStrategy) -> i64,
        now: Timestamp,
    ) -> Result<HashSet<String>, DatabaseError> {
        let mut changed = HashSet::new();

        self.open.retain(|_, open| {
            let takes_bets = now <= open.event.closes_at();

            if !takes_bets && open.missed(strategies(&open.channel), &mut self.last_skips) {
                changed.insert(open.channel.clone());
            }

            takes_bets
        });

        for open in self.open.values_mut() {
            for strategy in strategies(&open.channel) {
                if !open.looks_at(strategy) || bet_time(&open.event, &strategy.predictions) > now {
                    continue;
                }

                open.looked_at.insert(strategy.id.clone());

                if let Some(skip) = closed(&open.channel) {
                    self.last_skips
                        .insert(strategy.id.clone(), VirtualSkip::plain(skip));
                    open.waiting.insert(strategy.id.clone());
                    changed.insert(open.channel.clone());

                    continue;
                }

                let balance = balance_of(&open.channel, strategy);

                let decision = match decide(
                    &open.event,
                    &strategy.predictions,
                    balance,
                    Around::default(),
                ) {
                    Verdict::Bet(decision) => decision,
                    verdict => {
                        if let Some(skip) =
                            VirtualSkip::of(&verdict, &strategy.predictions, balance)
                        {
                            self.last_skips.insert(strategy.id.clone(), skip);
                            changed.insert(open.channel.clone());
                        }

                        if verdict.is_final(&strategy.predictions) {
                            open.decided.insert(strategy.id.clone());
                        } else {
                            open.waiting.insert(strategy.id.clone());
                        }

                        continue;
                    }
                };

                open.decided.insert(strategy.id.clone());
                self.last_skips.remove(&strategy.id);
                database.connection().execute(
                    "INSERT OR IGNORE INTO virtual_bet(account_id, channel, strategy_id,
                                                           prediction_id, outcome, stake, placed_at)
                         SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7
                         WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)",
                    params![
                        account_id,
                        open.channel,
                        strategy.id,
                        open.event.id,
                        decision.outcome_id,
                        decision.points,
                        now.as_millisecond(),
                    ],
                )?;
                changed.insert(open.channel.clone());
            }
        }

        Ok(changed)
    }
}

fn settle(
    database: &impl Database,
    account_id: &str,
    event: &PredictionEvent,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let mut connection = database.connection();
    let transaction = connection.transaction()?;

    {
        let mut open = transaction.prepare_cached(
            "SELECT channel, strategy_id, outcome, stake, placed_at FROM virtual_bet
             WHERE account_id = ?1 AND prediction_id = ?2 AND result IS NULL",
        )?;
        let bets: Vec<(String, String, String, i64, i64)> = open
            .query_map(params![account_id, event.id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut write = transaction.prepare_cached(
            "UPDATE virtual_bet SET result = ?5, payout = ?6, settled_at = ?7
             WHERE account_id = ?1 AND channel = ?2 AND strategy_id = ?3 AND prediction_id = ?4",
        )?;

        for (channel, strategy, outcome, stake, placed_at) in bets {
            // ! Heard of late, the prediction had closed: a real bet would have been refused.
            let too_late = event
                .locked_at
                .is_some_and(|locked| placed_at > locked.as_millisecond());
            let (result, payout) = if too_late {
                (BetResult::Refund, stake)
            } else {
                virtual_payout(event, &outcome, stake)
            };

            write.execute(params![
                account_id,
                channel,
                strategy,
                event.id,
                result.name(),
                payout,
                now.as_millisecond(),
            ])?;
        }
    }

    transaction.commit()?;

    Ok(())
}

// ! True when a bet was given back.
pub fn give_back_forgotten(
    database: &impl Database,
    account_id: &str,
    now: Timestamp,
) -> Result<bool, DatabaseError> {
    let given_back = database.connection().execute(
        "UPDATE virtual_bet SET result = ?3, payout = stake, settled_at = ?4
         WHERE account_id = ?1 AND result IS NULL AND placed_at < ?2",
        params![
            account_id,
            (now - FORGOTTEN_AFTER).as_millisecond(),
            BetResult::Refund.name(),
            now.as_millisecond(),
        ],
    )?;

    Ok(given_back > 0)
}
