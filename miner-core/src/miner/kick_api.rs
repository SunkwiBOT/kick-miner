use std::sync::Arc;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::error::Result;
use crate::kick::auth::Session;
use crate::kick::channels::{Channel as KickChannel, FollowsRead, LiveChannel};
use crate::kick::chat::Chat;
use crate::kick::drops::{ClaimOutcome, DropProgress};
use crate::kick::gamification::{Challenge, ChallengeClaim, Streak, UserLevel};
use crate::kick::predictions::{LatestPrediction, VoteOutcome};
use crate::kick::settings::WatchIntervalCache;
use crate::kick::viewer_socket::{self, ViewerEvent};
use crate::kick::KickClient;

// ! Pages capped generously: a follow list in the tens of thousands is
// unusual, and the manager's own `max` caller-side limit is reached long
// before this would matter.
const FOLLOWS_PAGES_MAX: usize = 200;

pub(crate) trait KickApi {
    async fn probe(&self) -> Result<Session>;

    fn set_username(&mut self, username: &str);

    // ! `ErrorCode::DataBlocked`, told by the calls already made.
    fn data_blocked(&self) -> bool;

    async fn drops_progress(&self) -> Result<Vec<DropProgress>>;

    async fn claim_drop(&self, reward_id: &str, campaign_id: &str) -> Result<ClaimOutcome>;

    async fn points_balance(&self, slug: &str) -> Result<Option<i64>>;

    async fn points_subscribed(&self, slug: &str) -> Result<bool>;

    async fn latest_prediction(&self, slug: &str) -> Result<Option<LatestPrediction>>;

    async fn vote_prediction(
        &self,
        slug: &str,
        outcome_id: &str,
        amount: i64,
    ) -> Result<VoteOutcome>;

    async fn level(&self) -> Result<UserLevel>;

    async fn streak(&self) -> Result<Streak>;

    async fn challenges(&self) -> Result<Vec<Challenge>>;

    async fn claim_challenge(&self, id: &str) -> Result<ChallengeClaim>;

    async fn followed_channels(&self, max: usize) -> Result<FollowsRead>;

    // ! Confirms a catalogue-level channel is actually live in the campaign's
    // category, and reads the `channel_id`/`livestream_id` the viewer socket
    // needs.
    async fn channel(&self, slug: &str) -> Result<KickChannel>;

    // ! Fallback target for an idle account watching for XP: the site's own
    // most-viewed live channels, filtered by category when one is given.
    async fn category_livestreams(
        &self,
        category_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<LiveChannel>>;

    fn start_viewer_socket(
        &self,
        channel_id: u64,
        slug: String,
        livestream_id: u64,
        settings: Arc<WatchIntervalCache>,
        cancel: CancellationToken,
        events: mpsc::Sender<(u64, ViewerEvent)>,
    );

    fn start_chat(&self, cancel: CancellationToken) -> Chat;
}

// ! `KickClient::name(self)` reaches the inherent method where one exists,
// which a path to the type picks before the trait's: these calls do not recurse.
impl KickApi for KickClient {
    async fn probe(&self) -> Result<Session> {
        crate::kick::auth::probe_session(&self.http, self.token(), self.account_id.as_deref()).await
    }

    fn set_username(&mut self, username: &str) {
        username.clone_into(&mut self.username);
    }

    fn data_blocked(&self) -> bool {
        self.http.data_blocked()
    }

    async fn drops_progress(&self) -> Result<Vec<DropProgress>> {
        crate::kick::drops::progress(&self.http, self.token(), self.account_id.as_deref()).await
    }

    async fn claim_drop(&self, reward_id: &str, campaign_id: &str) -> Result<ClaimOutcome> {
        crate::kick::drops::claim(
            &self.http,
            self.token(),
            reward_id,
            campaign_id,
            self.account_id.as_deref(),
        )
        .await
    }

    async fn points_balance(&self, slug: &str) -> Result<Option<i64>> {
        crate::kick::points::balance(&self.http, self.token(), slug, self.account_id.as_deref())
            .await
    }

    async fn points_subscribed(&self, slug: &str) -> Result<bool> {
        crate::kick::points::subscribed(&self.http, self.token(), slug, self.account_id.as_deref())
            .await
    }

    async fn latest_prediction(&self, slug: &str) -> Result<Option<LatestPrediction>> {
        crate::kick::predictions::latest(&self.http, self.token(), slug, self.account_id.as_deref())
            .await
    }

    async fn vote_prediction(
        &self,
        slug: &str,
        outcome_id: &str,
        amount: i64,
    ) -> Result<VoteOutcome> {
        crate::kick::predictions::vote(
            &self.http,
            self.token(),
            slug,
            outcome_id,
            amount,
            self.account_id.as_deref(),
        )
        .await
    }

    async fn level(&self) -> Result<UserLevel> {
        crate::kick::gamification::level(&self.http, self.token(), self.account_id.as_deref()).await
    }

    async fn streak(&self) -> Result<Streak> {
        crate::kick::gamification::streak(&self.http, self.token(), self.account_id.as_deref())
            .await
    }

    async fn challenges(&self) -> Result<Vec<Challenge>> {
        crate::kick::gamification::challenges(&self.http, self.token(), self.account_id.as_deref())
            .await
    }

    async fn claim_challenge(&self, id: &str) -> Result<ChallengeClaim> {
        crate::kick::gamification::claim_challenge(
            &self.http,
            self.token(),
            id,
            self.account_id.as_deref(),
        )
        .await
    }

    async fn followed_channels(&self, max: usize) -> Result<FollowsRead> {
        let token = self.token();
        let mut read = FollowsRead::default();
        let mut understood = true;
        let mut cursor: Option<String> = None;

        for _ in 0..FOLLOWS_PAGES_MAX {
            let page = crate::kick::channels::followed_page(
                &self.http,
                token,
                cursor.as_deref(),
                self.account_id.as_deref(),
            )
            .await?;

            understood &= page.complete;
            read.channels.extend(page.channels);

            if page.next.is_none() {
                read.complete = understood && read.channels.len() < max;

                break;
            }

            if read.channels.len() >= max {
                break;
            }

            cursor = page.next;
        }

        read.channels.truncate(max);

        Ok(read)
    }

    async fn channel(&self, slug: &str) -> Result<KickChannel> {
        let read = crate::kick::channels::channel(
            &self.http,
            Some(self.token()),
            slug,
            self.account_id.as_deref(),
        );

        self.http.channel_reads.read(slug, read).await
    }

    async fn category_livestreams(
        &self,
        category_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<LiveChannel>> {
        crate::kick::channels::category_livestreams(
            &self.http,
            Some(self.token()),
            category_id,
            limit,
            self.account_id.as_deref(),
        )
        .await
    }

    fn start_viewer_socket(
        &self,
        channel_id: u64,
        slug: String,
        livestream_id: u64,
        settings: Arc<WatchIntervalCache>,
        cancel: CancellationToken,
        events: mpsc::Sender<(u64, ViewerEvent)>,
    ) {
        let (sender, mut receiver) = mpsc::channel(32);
        let client = self.clone();
        let stop = cancel.clone();

        tokio::spawn(async move {
            viewer_socket::run(
                client,
                channel_id,
                slug,
                livestream_id,
                &settings,
                cancel,
                sender,
            )
            .await;
        });

        // ! With nobody left to tell, the socket stops too.
        tokio::spawn(async move {
            while let Some(event) = receiver.recv().await {
                if events.send((channel_id, event)).await.is_err() {
                    stop.cancel();

                    return;
                }
            }
        });
    }

    fn start_chat(&self, cancel: CancellationToken) -> Chat {
        Chat::start(self.clone(), cancel)
    }
}
