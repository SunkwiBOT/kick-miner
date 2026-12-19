use super::*;
use crate::kick::gamification::Challenge;

impl<T: KickApi> AccountMiner<T> {
    // ! Level/XP, streak and challenges every 5 min, auto-claiming every
    // eligible one.
    pub(super) async fn refresh_gamification(&mut self, now: tokio::time::Instant) {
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

        if let Ok(streak) = self.client.streak().await {
            self.gamification.streak_days = Some(streak.current_streak);
        }

        if let Ok(challenges) = self.client.challenges().await {
            self.gamification.challenges = challenges.iter().map(|c| self.view_of(c)).collect();

            for challenge in eligible_challenges(self.settings.auto_open_cases, challenges) {
                self.claim_challenge(&challenge).await;
            }
        }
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
                    reward: claim
                        .card_url
                        .clone()
                        .or_else(|| claim.thumbnail_url.clone()),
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
                    view.last_reward_name = claim.reward_name;
                    view.last_reward_rarity = claim.rarity;
                    view.last_reward_image_url = claim.card_url.or(claim.thumbnail_url);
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

// ! Cases and the Daily Reward auto-open together, same spirit as
// `drops.auto_claim`, switchable per account (`AccountSettings::auto_open_cases`).
fn eligible_challenges(auto_open_cases: bool, challenges: Vec<Challenge>) -> Vec<Challenge> {
    if !auto_open_cases {
        return Vec::new();
    }

    challenges.into_iter().filter(Challenge::eligible).collect()
}
