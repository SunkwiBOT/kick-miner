// ! « Add the channels I follow »: each account's follow list read at its interval, on demand and
// when it is turned on, then applied to its channel list as an edit of the latest settings.

use super::*;
use crate::config::ChannelPointsSettings;
use miner_kit::follow_sync::{
    FollowList, FollowSyncState, FollowSyncView, Followed, Outcome, Save,
};

const FOLLOW_SYNC_TICK: Duration = Duration::from_secs(20);
// ! A run asked by hand waits this long after the last one.
const FOLLOW_SYNC_GAP: jiff::SignedDuration = jiff::SignedDuration::from_secs(10);
pub(super) struct FollowSyncs {
    states: std::sync::Mutex<HashMap<String, FollowSyncState>>,
    running: std::sync::Mutex<HashSet<String>>,
    asked: Notify,
}

impl FollowSyncs {
    pub(super) fn open(store: &Store) -> Result<Self> {
        Ok(Self {
            states: std::sync::Mutex::new(store.follow_syncs()?),
            running: std::sync::Mutex::default(),
            asked: Notify::new(),
        })
    }

    fn state(&self, account_id: &str) -> FollowSyncState {
        locked(&self.states)
            .get(account_id)
            .cloned()
            .unwrap_or_default()
    }

    pub(super) fn view(&self, account_id: &str) -> FollowSyncView {
        let running = locked(&self.running).contains(account_id);

        locked(&self.states)
            .get(account_id)
            .map_or_else(FollowSyncView::default, |state| state.view(running))
    }

    // ! Changed under `account_settings` only, along with the settings it speaks of.
    pub(super) fn keep(&self, account_id: &str, state: FollowSyncState) {
        locked(&self.states).insert(account_id.to_owned(), state);
    }

    pub(super) fn forget(&self, account_id: &str) {
        locked(&self.states).remove(account_id);
    }

    pub(super) fn wake(&self) {
        self.asked.notify_one();
    }
}

struct Running<'a> {
    manager: &'a Manager,
    account_id: &'a str,
}

impl<'a> Running<'a> {
    fn start(manager: &'a Manager, account_id: &'a str) -> Option<Self> {
        if !locked(&manager.follow_syncs.running).insert(account_id.to_owned()) {
            return None;
        }

        manager.changed.notify_waiters();

        Some(Self {
            manager,
            account_id,
        })
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        locked(&self.manager.follow_syncs.running).remove(self.account_id);
        self.manager.changed.notify_waiters();
    }
}

impl Manager {
    // ! One account after the other: they may share an address.
    pub(super) async fn follow_sync_loop(self: Arc<Self>) {
        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = tokio::time::sleep(FOLLOW_SYNC_TICK) => {}
                _ = self.follow_syncs.asked.notified() => {}
            }

            for account_id in self.follow_syncs_due(Timestamp::now()).await {
                tokio::select! {
                    _ = self.cancel.cancelled() => return,
                    run = self.run_follow_sync(&account_id) => {
                        if let Err(error) = run {
                            tracing::debug!(%error, account = %account_id, "the followed channels were not read");
                        }
                    }
                }
            }
        }
    }

    // ! A paused account asks Kick nothing, but for the first run its user just turned on.
    async fn follow_syncs_due(&self, now: Timestamp) -> Vec<String> {
        let quiet = *self.quiet_window.borrow();
        let accounts = self.accounts.lock().await;

        accounts
            .iter()
            .filter(|(id, handle)| {
                let settings = handle.settings.borrow();
                let sync = &settings.channel_points.follow_sync;

                if !sync.enabled
                    || !settings.farms_points()
                    || handle.snapshot.borrow().status == AccountStatus::LoginRequired
                {
                    return false;
                }

                let paused = quiet
                    || !settings.enabled
                    || settings.paused_until.is_some_and(|until| now < until);
                let state = self.follow_syncs.state(id);

                state.due(sync.interval, now) && !(paused && state.last_at().is_some())
            })
            .map(|(id, _)| id.clone())
            .collect()
    }

    // ! Asked by hand. A list Kick did not give is no error here: the run tells it.
    pub async fn sync_follows(&self, account_id: &str) -> Result<()> {
        let recent = self
            .follow_syncs
            .state(account_id)
            .last_at()
            .is_some_and(|at| Timestamp::now().duration_since(at).abs() < FOLLOW_SYNC_GAP);

        if recent {
            return Err(Error::ActionRateLimited);
        }

        self.run_follow_sync(account_id).await
    }

    async fn run_follow_sync(&self, account_id: &str) -> Result<()> {
        let Some(_running) = Running::start(self, account_id) else {
            return Ok(());
        };
        let read = match self.account_access(account_id).await {
            Ok(client) => client.followed_channels(FOLLOWS_MAX).await,
            Err(error) => Err(error),
        };

        match read {
            Ok(read) => {
                let own = self.own_channel(account_id).await;
                let follows = FollowList {
                    channels: read
                        .channels
                        .into_iter()
                        .filter_map(|channel| {
                            Some(Followed {
                                login: crate::logins::normalize_login(&channel.slug)?,
                                id: channel.id,
                            })
                        })
                        .filter(|channel| own.as_deref() != Some(channel.login.as_str()))
                        .collect(),
                    complete: read.complete,
                };

                self.apply_follows(account_id, &follows).await
            }
            // ! The account's own state tells these: signed out, locked or gone.
            Err(error @ (Error::Unauthorized | Error::VaultLocked | Error::UnknownAccount(_))) => {
                Err(error)
            }
            Err(error) => {
                tracing::info!(%error, account = %account_id, "the followed channels were not read: the list stays as it is");

                let _guard = self.account_settings.lock().await;
                let mut state = self.follow_syncs.state(account_id);

                state.failed(Timestamp::now());
                self.store.save_follow_sync(account_id, &state)?;
                self.follow_syncs.keep(account_id, state);

                Ok(())
            }
        }
    }

    pub(super) async fn apply_follows(&self, account_id: &str, follows: &FollowList) -> Result<()> {
        let _guard = self.account_settings.lock().await;
        let mut settings = self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?
            .settings;
        let points = &mut settings.channel_points;

        // ! Turned off while the list was being read.
        if !points.follow_sync.enabled {
            return Ok(());
        }

        let mut state = self.follow_syncs.state(account_id);
        let revision = points.follow_sync.revision.saturating_add(1);
        let outcome = state.run(
            &mut points.streamers,
            &points.follow_sync.options,
            follows,
            revision,
            |_| None,
            Timestamp::now(),
        );

        if outcome == Outcome::Doubtful {
            tracing::info!(account = %account_id, "Kick gave no followed channel at all: the list stays as it is until another read says the same");
        }

        if outcome == (Outcome::Applied { changed: true }) {
            points.follow_sync.revision = revision;
            self.store
                .save_settings_and_follows(account_id, &settings, Some(&state))?;
            self.follow_syncs.keep(account_id, state);
            self.send_settings(account_id, settings).await;
        } else {
            self.store.save_follow_sync(account_id, &state)?;
            self.follow_syncs.keep(account_id, state);
        }

        Ok(())
    }

    // ! What a save means for the synced channels, under the lock it holds: the state to store
    // with it, none when the account never used the sync.
    pub(super) async fn follows_saved(
        &self,
        account_id: &str,
        stored: &ChannelPointsSettings,
        next: &mut ChannelPointsSettings,
    ) -> Option<FollowSyncState> {
        let turned_on = next.follow_sync.enabled && !stored.follow_sync.enabled;
        let kept = stored.follow_sync.revision;
        let seen = Some(next.follow_sync.revision)
            .filter(|seen| *seen <= kept)
            .unwrap_or_default();

        next.follow_sync.revision = kept.saturating_add(u32::from(turned_on));

        if !next.follow_sync.enabled && kept == 0 {
            return None;
        }

        let mut state = self.follow_syncs.state(account_id);

        if turned_on {
            state.restart();
        }

        state.saved(
            &mut next.streamers,
            &Save {
                stored: &stored.streamers,
                options: &next.follow_sync.options,
                enabled: next.follow_sync.enabled,
                seen,
            },
            |_| None,
        );

        Some(state)
    }

    async fn own_channel(&self, account_id: &str) -> Option<String> {
        self.accounts
            .lock()
            .await
            .get(account_id)?
            .snapshot
            .borrow()
            .own_channel
            .as_deref()
            .and_then(crate::logins::normalize_login)
    }
}
