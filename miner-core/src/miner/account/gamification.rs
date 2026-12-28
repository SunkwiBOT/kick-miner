use super::*;
use crate::api::StreakView;
use crate::kick::gamification::{Challenge, Streak};
use crate::kick::types::saturated;
use jiff::tz::TimeZone;

// ! How long before the end of Kick's day a streak it does not count yet is told: the Daily Reward
// asks an hour of watching.
pub(super) const STREAK_WARNING: jiff::SignedDuration = jiff::SignedDuration::from_hours(3);

impl<T: KickApi> AccountMiner<T> {
    // ! Level/XP, streak and challenges every 5 min, auto-claiming every
    // eligible one.
    pub(super) async fn refresh_gamification(&mut self, now: tokio::time::Instant, at: Timestamp) {
        let due = self
            .gamification_at
            .is_none_or(|at| now.duration_since(at) >= GAMIFICATION_INTERVAL);

        if !due {
            return;
        }

        self.gamification_at = Some(now);

        match self.client.level().await {
            Ok(level) => {
                let previous_level = self.gamification.level;

                if let Some(previous) = previous_level {
                    if previous < level.level {
                        self.tell_level_up(previous, level.level);
                    }
                }

                self.gamification.level = Some(level.level);
                self.gamification.progress_xp = Some(level.progress_xp);
                self.gamification.xp_to_next_level = Some(level.xp_to_next_level);
                self.gamification.total_xp = Some(level.total_xp);
                self.gamification.badge_image_url = level.badge_image_url;
            }
            Err(error) => self.handle_error(error).await,
        }

        let Some(day_ends_at) = day_end(at) else {
            return;
        };
        let mut streak = self.client.streak().await.ok();
        let mut held_until = None;
        let mut minutes_left = None;

        self.note_streak_read(streak.as_ref(), day_ends_at);

        if let Ok(challenges) = self.client.challenges().await {
            self.gamification.challenges = challenges.iter().map(|c| self.view_of(c)).collect();
            minutes_left = challenges
                .iter()
                .find(|challenge| {
                    challenge.keeps_streak && challenge.in_minutes && challenge.claimed_at.is_none()
                })
                .map(|daily| saturated(daily.threshold.saturating_sub(daily.progress)));

            for challenge in eligible_challenges(self.settings.auto_open_cases, challenges) {
                if challenge.keeps_streak {
                    held_until = self.hold_reward(at, day_ends_at);

                    if held_until.is_some() {
                        continue;
                    }
                }

                self.claim_challenge(&challenge).await;

                // ! The Daily Reward just opened counts the day: what was read before it is not said.
                if challenge.keeps_streak {
                    streak = self.client.streak().await.ok();
                    self.gamification.streak = None;
                }
            }
        }

        if let Some(streak) = streak {
            self.gamification.streak_days = Some(streak.current_streak);
            self.gamification.streak = streak_view(streak, minutes_left, held_until, day_ends_at);
            self.warn_streak(at);
        }
    }

    // ! Once a day, while there is still the time to watch for it. After a missed day, watching alone
    // saves nothing: the overview asks for the recharge.
    pub(super) fn warn_streak(&mut self, now: Timestamp) {
        let Some(streak) = self.gamification.streak.as_ref().filter(|streak| {
            !streak.today_done
                && streak.missed_days.is_none()
                && now >= streak.warn_at
                && self.streak_warned != Some(streak.day_ends_at)
        }) else {
            return;
        };
        let (days, ends_at) = (streak.days, streak.day_ends_at);

        self.streak_warned = Some(ends_at);
        self.tell_streak(
            Notice::StreakAtStake,
            days,
            ends_at,
            format!("The day streak ({days}) is at stake: today does not count yet"),
        );
    }

    // ! Not again after a restart: the journal keeps what was told.
    pub(super) fn tell_streak(
        &mut self,
        notice: Notice,
        days: u32,
        ends_at: Timestamp,
        title: String,
    ) {
        let told = self
            .context
            .store
            .told_notice(&self.id, notice, ends_at)
            .unwrap_or_else(|error| {
                tracing::warn!(account = %self.login, %error, "the journal could not be read");

                false
            });

        if told {
            return;
        }

        let event = self.emit(EventKind::Info, title).context(EventContext {
            notice: Some(notice),
            count: Some(days),
            ends_at: Some(ends_at),
            ..EventContext::default()
        });

        self.publish(event);
    }

    async fn claim_challenge(&mut self, challenge: &Challenge) {
        match self.client.claim_challenge(&challenge.id).await {
            Ok(claim) => {
                let name = claim
                    .reward_name
                    .clone()
                    .unwrap_or_else(|| challenge.name.clone());
                let context = EventContext {
                    challenge_name: Some(challenge.name.clone()),
                    reward: claim.picture(),
                    reward_name: claim.reward_name.clone(),
                    rarity: claim.rarity.clone(),
                    ..EventContext::default()
                };

                let event = self
                    .emit(EventKind::RewardClaimed, format!("Claimed {name}"))
                    .context(context);

                self.publish(event);

                if let Some(view) = self
                    .gamification
                    .challenges
                    .iter_mut()
                    .find(|view| view.id == challenge.id)
                {
                    view.claimable = false;
                    view.claimed_at = Some(Timestamp::now());
                    view.last_reward_image_url = claim.picture();
                    view.last_reward_name = claim.reward_name;
                    view.last_reward_rarity = claim.rarity;
                }
            }
            Err(error) => self.handle_error(error).await,
        }
    }

    fn tell_level_up(&mut self, previous: u32, level: u32) {
        let context = EventContext {
            previous_level: Some(previous),
            level: Some(level),
            ..EventContext::default()
        };

        let event = self
            .emit(EventKind::LevelUp, format!("Reached level {level}"))
            .context(context);

        self.publish(event);
    }

    fn view_of(&self, challenge: &Challenge) -> ChallengeView {
        let previous = self
            .gamification
            .challenges
            .iter()
            .find(|view| view.id == challenge.id);

        ChallengeView {
            id: challenge.id.clone(),
            name: challenge.name.clone(),
            is_daily: challenge.is_daily(),
            progress: challenge.progress,
            threshold: challenge.threshold,
            in_minutes: challenge.in_minutes,
            ends_at: challenge.ends_at,
            claimable: challenge.eligible(),
            claimed_at: challenge.claimed_at,
            last_reward_name: previous.and_then(|view| view.last_reward_name.clone()),
            last_reward_rarity: previous.and_then(|view| view.last_reward_rarity.clone()),
            last_reward_image_url: previous.and_then(|view| view.last_reward_image_url.clone()),
        }
    }
}

fn day_end(now: Timestamp) -> Option<Timestamp> {
    let tomorrow = now.to_zoned(TimeZone::UTC).date().tomorrow().ok()?;

    Some(tomorrow.to_zoned(TimeZone::UTC).ok()?.timestamp())
}

// ! `None` without a streak, and for a day Kick said nothing of.
fn streak_view(
    streak: Streak,
    minutes_left: Option<u32>,
    held_until: Option<Timestamp>,
    day_ends_at: Timestamp,
) -> Option<StreakView> {
    let today_done = streak.today_done?;

    (streak.current_streak > 0).then_some(StreakView {
        days: streak.current_streak,
        week: streak.week,
        recharges: streak.recharges,
        missed_days: streak.missed_days,
        today_done,
        minutes_left: minutes_left.filter(|_| !today_done),
        reward_held_until: held_until.filter(|_| streak.missed_days.is_some()),
        warn_at: day_ends_at - STREAK_WARNING,
        day_ends_at,
    })
}

// ! Cases and the Daily Reward auto-open together, same spirit as
// `drops.auto_claim`, switchable per account (`AccountSettings::auto_open_cases`).
fn eligible_challenges(auto_open_cases: bool, challenges: Vec<Challenge>) -> Vec<Challenge> {
    if !auto_open_cases {
        return Vec::new();
    }

    challenges.into_iter().filter(Challenge::eligible).collect()
}
