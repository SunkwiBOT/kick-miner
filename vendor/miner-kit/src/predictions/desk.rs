// ! What an account keeps of its betting between two predictions, beside the bets themselves: the
// loss count of each channel and its stop, the virtual strategies, and whose balance the next
// credit tells.

use std::collections::HashMap;

use jiff::{SignedDuration, Timestamp};
use rusqlite::params;
use serde::Serialize;

use super::decision::MIN_PREDICTION_POINTS;
use super::event::PredictionEvent;
use super::history::BetResult;
use super::losses::{self, ChannelLoss};
use super::settings::PredictionSettings;
use super::virtual_bets::{give_back_forgotten, payout, VirtualBets};
use crate::sql::{Database, DatabaseError};

// ! A bet whose result has not come by then never will.
const STAKE_FORGOTTEN_AFTER: SignedDuration = SignedDuration::from_hours(48);

// ! What the channel's bets have lost so far, shown while a limit is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BetLossType"))]
pub struct BetLoss {
    pub lost: i64,
    // ! Betting stopped there: only the user turns it back on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub stopped_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitReached {
    pub channel: String,
    pub lost: i64,
}

// ! A bet whose result was never told: it counts as lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unanswered {
    pub channel: String,
    pub stake: i64,
}

// ! What a bet may still lose on a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room {
    // ! No limit there.
    Free,
    Left(i64),
    // ! Stopped, or held by the bets still open.
    Closed,
    // ! The limit is reached and nothing has said it yet: to be stopped.
    Reached,
    // ! The count could not be read or written: no bet goes rather than one too many.
    Unread,
}

#[derive(Debug, Clone, Copy)]
pub struct BetChannel<'a> {
    pub id: &'a str,
    pub login: &'a str,
}

#[derive(Debug, Clone)]
struct Stake {
    channel_id: String,
    channel: String,
    outcome: String,
    stake: i64,
    placed_at: Timestamp,
    // ! The platform said it took it: before that, a request may have failed on the way.
    confirmed: bool,
}

#[derive(Default)]
pub struct BettingDesk {
    account_id: String,
    // ! By channel id.
    losses: HashMap<String, ChannelLoss>,
    // ! By prediction, the app's own bets whose result has not come.
    stakes: HashMap<String, Stake>,
    unread: bool,
    // ! By channel, the settled bet whose credit has not been seen yet.
    awaiting_credit: HashMap<String, String>,
    virtual_bets: VirtualBets,
}

fn load_stakes(
    database: &impl Database,
    account_id: &str,
) -> Result<HashMap<String, Stake>, DatabaseError> {
    let connection = database.connection();
    let mut statement = connection.prepare_cached(
        "SELECT prediction_id, channel_id, channel, outcome, stake, placed_at, confirmed
         FROM prediction_stake WHERE account_id = ?1",
    )?;
    let stakes = statement
        .query_map([account_id], |row| {
            Ok((
                row.get(0)?,
                Stake {
                    channel_id: row.get(1)?,
                    channel: row.get(2)?,
                    outcome: row.get(3)?,
                    stake: row.get(4)?,
                    placed_at: Timestamp::from_millisecond(row.get(5)?).unwrap_or(Timestamp::MIN),
                    confirmed: row.get(6)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;

    Ok(stakes)
}

// ! Both or neither: a stop between the two would count the same stake again.
fn write_settled(
    database: &impl Database,
    account_id: &str,
    event_id: &str,
    channel_id: &str,
    loss: Option<&ChannelLoss>,
) -> Result<(), DatabaseError> {
    let mut connection = database.connection();
    let transaction = connection.transaction()?;

    if let Some(loss) = loss {
        losses::save(&transaction, account_id, channel_id, loss)?;
    }

    transaction.execute(
        "DELETE FROM prediction_stake WHERE account_id = ?1 AND prediction_id = ?2",
        params![account_id, event_id],
    )?;
    transaction.commit()?;

    Ok(())
}

impl BettingDesk {
    // ! Nothing read yet: until `read` succeeds, no channel with a limit bets.
    pub fn new(account_id: &str) -> Self {
        Self {
            account_id: account_id.to_owned(),
            unread: true,
            ..Self::default()
        }
    }

    pub fn is_unread(&self) -> bool {
        self.unread
    }

    pub fn read(&mut self, database: &impl Database, now: Timestamp) -> Result<(), DatabaseError> {
        self.unread = true;
        give_back_forgotten(database, &self.account_id, now)?;
        self.losses = losses::load(database, &self.account_id)?;
        self.stakes = load_stakes(database, &self.account_id)?;
        self.unread = false;

        Ok(())
    }

    // ! The virtual bets whose result never came. True when one was given back.
    pub fn give_back(
        &self,
        database: &impl Database,
        now: Timestamp,
    ) -> Result<bool, DatabaseError> {
        give_back_forgotten(database, &self.account_id, now)
    }

    // ! What the memory holds and the database could not take is no longer to be trusted.
    fn written<V>(&mut self, result: Result<V, DatabaseError>) -> Result<V, DatabaseError> {
        self.unread |= result.is_err();

        result
    }

    // ! The account's virtual strategies, with the id their bets are kept under.
    pub fn virtual_desk(&mut self) -> (&str, &mut VirtualBets) {
        (&self.account_id, &mut self.virtual_bets)
    }

    pub fn virtual_bets(&self) -> &VirtualBets {
        &self.virtual_bets
    }

    // ! Kept across a restart: a prediction already bet on is never bet on again.
    pub fn has_bet(&self, event_id: &str) -> bool {
        self.stakes.contains_key(event_id)
    }

    // ! By login, the channels with a bet whose result has not come, one of before a restart included.
    pub fn awaited_channels(&self) -> impl Iterator<Item = &str> {
        self.stakes.values().map(|stake| stake.channel.as_str())
    }

    // ! By its name only while its id is not known: another channel may have taken that name since.
    fn count_of(&self, login: &str, id: Option<&str>) -> Option<(&String, &ChannelLoss)> {
        match id {
            Some(id) => self.losses.get_key_value(id),
            None => self.losses.iter().find(|(_, loss)| loss.channel == login),
        }
    }

    pub fn room(&mut self, channel: BetChannel<'_>, settings: &PredictionSettings) -> Room {
        let Some(limit) = settings.active_loss_limit() else {
            return Room::Free;
        };

        if self.unread {
            return Room::Unread;
        }

        let loss = self.losses.get_mut(channel.id).map(|loss| {
            // ! The channel's name today: the settings and « Turn back on » find the count by it.
            if loss.channel != channel.login {
                channel.login.clone_into(&mut loss.channel);
            }

            &*loss
        });
        let lost = match loss {
            Some(loss) if loss.stopped_at.is_some() => return Room::Closed,
            Some(loss) if loss.reaches(limit) => return Room::Reached,
            Some(loss) => loss.lost,
            None => 0,
        };
        let open: i64 = self
            .stakes
            .values()
            .filter(|bet| bet.channel_id == channel.id)
            .map(|bet| bet.stake)
            .sum();
        let left = i64::from(limit) - lost - open;

        if left < MIN_PREDICTION_POINTS {
            Room::Closed
        } else {
            Room::Left(left)
        }
    }

    // ! `id` where the channel is known: its name alone finds it otherwise.
    pub fn loss(
        &self,
        login: &str,
        id: Option<&str>,
        settings: &PredictionSettings,
    ) -> Option<BetLoss> {
        settings.active_loss_limit()?;

        Some(
            self.count_of(login, id)
                .map_or_else(BetLoss::default, |(_, loss)| BetLoss {
                    lost: loss.lost,
                    stopped_at: loss.stopped_at,
                }),
        )
    }

    // ! A changed limit is judged at once, on what is already lost.
    pub fn judge_limit(
        &mut self,
        database: &impl Database,
        login: &str,
        id: Option<&str>,
        limit: Option<u32>,
        now: Timestamp,
    ) -> Result<Option<LimitReached>, DatabaseError> {
        let Some((id, loss)) = self.count_of(login, id) else {
            return Ok(None);
        };
        let (id, stopped) = (id.clone(), loss.stopped_at.is_some());

        match limit {
            // ! Without its limit, a count starts from nothing if one comes back.
            None => {
                losses::clear(database, &self.account_id, &id)?;
                self.losses.remove(&id);

                Ok(None)
            }
            Some(limit) if !stopped && loss.reaches(limit) => self
                .stop(database, BetChannel { id: &id, login }, now)
                .map(Some),
            Some(_) => Ok(None),
        }
    }

    pub fn stop(
        &mut self,
        database: &impl Database,
        channel: BetChannel<'_>,
        now: Timestamp,
    ) -> Result<LimitReached, DatabaseError> {
        let loss = self.losses.entry(channel.id.to_owned()).or_default();

        loss.channel = channel.login.to_owned();
        loss.stopped_at = Some(now);

        let loss = loss.clone();
        let saved = losses::save(&database.connection(), &self.account_id, channel.id, &loss);

        self.written(saved)?;

        Ok(LimitReached {
            channel: loss.channel,
            lost: loss.lost,
        })
    }

    // ! Written before the bet leaves, so nothing that happens on the way forgets it. `now`: the
    // platform's time, which stamps the predictions it is compared with.
    pub fn placing(
        &mut self,
        database: &impl Database,
        event_id: &str,
        channel: BetChannel<'_>,
        outcome: &str,
        stake: i64,
        now: Timestamp,
    ) -> Result<(), DatabaseError> {
        let written = database
            .connection()
            .execute(
                "INSERT OR REPLACE INTO prediction_stake
                     (account_id, prediction_id, channel_id, channel, outcome, stake, placed_at, confirmed)
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, 0
                 WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)",
                params![
                    self.account_id,
                    event_id,
                    channel.id,
                    channel.login,
                    outcome,
                    stake,
                    now.as_millisecond()
                ],
            )
            .map_err(DatabaseError::from);

        self.written(written)?;
        self.stakes.insert(
            event_id.to_owned(),
            Stake {
                channel_id: channel.id.to_owned(),
                channel: channel.login.to_owned(),
                outcome: outcome.to_owned(),
                stake,
                placed_at: now,
                confirmed: false,
            },
        );

        Ok(())
    }

    // ! The platform's word on a bet of the app: its answer, or the account's own bet read back.
    pub fn confirmed(
        &mut self,
        database: &impl Database,
        event_id: &str,
        stake: i64,
    ) -> Result<(), DatabaseError> {
        let Some(bet) = self.stakes.get_mut(event_id) else {
            return Ok(());
        };

        if bet.confirmed && bet.stake == stake {
            return Ok(());
        }

        bet.confirmed = true;
        bet.stake = stake;

        let written = database
            .connection()
            .execute(
                "UPDATE prediction_stake SET confirmed = 1, stake = ?3
                 WHERE account_id = ?1 AND prediction_id = ?2",
                params![self.account_id, event_id, stake],
            )
            .map(drop)
            .map_err(DatabaseError::from);

        self.written(written)
    }

    // ! The platform refused it: nothing was staked.
    pub fn refused(
        &mut self,
        database: &impl Database,
        event_id: &str,
    ) -> Result<(), DatabaseError> {
        if self.stakes.remove(event_id).is_none() {
            return Ok(());
        }

        let written = database
            .connection()
            .execute(
                "DELETE FROM prediction_stake WHERE account_id = ?1 AND prediction_id = ?2",
                params![self.account_id, event_id],
            )
            .map(drop)
            .map_err(DatabaseError::from);

        self.written(written)
    }

    // ! The prediction's last word shows no bet of the account: one never confirmed did not go.
    pub fn never_placed(
        &mut self,
        database: &impl Database,
        event_id: &str,
    ) -> Result<(), DatabaseError> {
        if self.stakes.get(event_id).is_none_or(|bet| bet.confirmed) {
            return Ok(());
        }

        self.refused(database, event_id)
    }

    // ! Told when this result is the one that reaches the limit. The first word on it counts, the
    // account's own or the prediction's end.
    pub fn settled(
        &mut self,
        database: &impl Database,
        event_id: &str,
        result: BetResult,
        payout: i64,
        limit_of: impl Fn(&str, &str) -> Option<u32>,
        now: Timestamp,
    ) -> Result<Option<LimitReached>, DatabaseError> {
        let Some(bet) = self.stakes.get(event_id).cloned() else {
            return Ok(None);
        };
        let payout = if result == BetResult::Refund {
            bet.stake
        } else {
            payout
        };
        let counted = limit_of(&bet.channel_id, &bet.channel).map(|limit| {
            let mut loss = self
                .losses
                .get(&bet.channel_id)
                .cloned()
                .unwrap_or_default();

            loss.channel = bet.channel.clone();

            let reached = loss.settle(bet.stake, payout, limit, now);

            (loss, reached)
        });
        let written = write_settled(
            database,
            &self.account_id,
            event_id,
            &bet.channel_id,
            counted.as_ref().map(|(loss, _)| loss),
        );

        self.written(written)?;
        self.stakes.remove(event_id);

        Ok(counted.and_then(|(loss, reached)| {
            let lost = loss.lost;

            self.losses.insert(bet.channel_id, loss);

            reached.then_some(LimitReached {
                channel: bet.channel,
                lost,
            })
        }))
    }

    // ! The prediction's own end settles a bet whose result the account was never told. One the
    // platform never said it took may count against the limit, never for it.
    pub fn ended(
        &mut self,
        database: &impl Database,
        event: &PredictionEvent,
        limit_of: impl Fn(&str, &str) -> Option<u32>,
        now: Timestamp,
    ) -> Result<Option<LimitReached>, DatabaseError> {
        let Some(bet) = self.stakes.get(&event.id) else {
            return Ok(None);
        };
        let (result, payout) = match payout(event, &bet.outcome, bet.stake, 0) {
            (BetResult::Win, _) if !bet.confirmed => (BetResult::Refund, bet.stake),
            settled => settled,
        };

        self.settled(database, &event.id, result, payout, limit_of, now)
    }

    // ! Bets whose result can no longer come, each counted as lost where a limit counts: those of
    // the channel's predictions before `latest`, or, without one, those older than two days.
    pub fn give_up(
        &mut self,
        database: &impl Database,
        latest: Option<&PredictionEvent>,
        limit_of: impl Fn(&str, &str) -> Option<u32>,
        now: Timestamp,
    ) -> Result<(Vec<Unanswered>, Option<LimitReached>), DatabaseError> {
        let gone: Vec<(String, Stake)> = self
            .stakes
            .iter()
            .filter(|(id, bet)| match latest {
                Some(event) => {
                    bet.channel_id == event.channel_id
                        && **id != event.id
                        && bet.placed_at < event.created_at
                }
                None => bet.placed_at < now - STAKE_FORGOTTEN_AFTER,
            })
            .map(|(id, bet)| (id.clone(), bet.clone()))
            .collect();
        let mut unanswered = Vec::new();
        let mut reached = None;

        for (id, bet) in gone {
            let counts = limit_of(&bet.channel_id, &bet.channel).is_some();
            let stopped = self.settled(database, &id, BetResult::Lose, 0, &limit_of, now)?;

            reached = reached.or(stopped);

            if counts {
                unanswered.push(Unanswered {
                    channel: bet.channel,
                    stake: bet.stake,
                });
            }
        }

        Ok((unanswered, reached))
    }

    // ! « Turn back on »: the count starts again from nothing.
    pub fn resume(
        &mut self,
        database: &impl Database,
        login: &str,
        id: Option<&str>,
    ) -> Result<(), DatabaseError> {
        let Some(id) = self.count_of(login, id).map(|(id, _)| id.clone()) else {
            return Ok(());
        };

        losses::clear(database, &self.account_id, &id)?;
        self.losses.remove(&id);

        Ok(())
    }

    pub fn await_credit(&mut self, channel: &str, event_id: &str) {
        self.awaiting_credit
            .insert(channel.to_owned(), event_id.to_owned());
    }

    pub fn credited(&mut self, channel: &str) -> Option<String> {
        self.awaiting_credit.remove(channel)
    }
}
