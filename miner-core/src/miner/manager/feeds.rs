use super::*;
use miner_kit::account::site_events::SiteEvent;

impl Manager {
    pub(super) async fn event_loop(self: Arc<Self>, mut receiver: broadcast::Receiver<MinerEvent>) {
        self.prune_history().await;

        let mut pruned = tokio::time::Instant::now();
        let mut tick = tokio::time::interval(REQUESTS_TICK);

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break,
                _ = tick.tick() => {
                    self.requests.close_due();

                    if pruned.elapsed() > HISTORY_PRUNE_EVERY {
                        pruned = tokio::time::Instant::now();
                        self.prune_history().await;
                    }
                }
                event = receiver.recv() => match event {
                    Ok(event) => {
                        self.remember(&event);
                        self.send_site_event(&event).await;
                        self.notifier.notify(event);
                        self.changed.notify_waiters();
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        self.reload_recent();
                        self.changed.notify_waiters();
                    }
                    Err(_) => break,
                }
            }
        }
    }

    // ! The site events an account event carries, each sent while the user's switch for its kind
    // is on and the account's notifications are: the site turns them into one on the user's devices.
    async fn send_site_event(&self, event: &MinerEvent) {
        if event.site.is_empty() {
            return;
        }

        let settings = self.global_settings().await.notifications;

        if !miner_kit::notifications::account_notified(&settings.muted_accounts, &event.account_id)
        {
            return;
        }

        for detail in event
            .site
            .iter()
            .filter(|detail| settings.site.sends(detail))
        {
            if let Some(site_event) = SiteEvent::new(
                crate::account::PLATFORM,
                &event.account_id,
                &event.account_login,
                event.at,
                detail.clone(),
            ) {
                self.site_account.send_event(site_event);
            }
        }
    }

    pub(super) fn recent(&self) -> std::sync::MutexGuard<'_, VecDeque<MinerEvent>> {
        locked(&self.recent)
    }

    pub(super) fn remember(&self, event: &MinerEvent) {
        if !event.kind.in_recent() {
            return;
        }

        let mut recent = self.recent();

        recent.push_front(event.clone());
        recent.truncate(RECENT_EVENTS);
    }

    pub(super) fn reload_recent(&self) {
        match read_recent(&self.store) {
            Ok(events) => *self.recent() = events.into(),
            Err(error) => tracing::warn!(%error, "recent events not read again"),
        }
    }

    pub(super) fn start_failures(&self) -> std::sync::MutexGuard<'_, HashMap<String, Error>> {
        locked(&self.start_failures)
    }

    pub(super) async fn catalog_loop(self: Arc<Self>) {
        let mut wait = self.catalog.first_wait().await;
        // ! A sign-in or a sign-out changes the allowance the list is read under: read at once.
        let mut signed_in = self.site_account.signed_in_changes();

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => return,
                _ = tokio::time::sleep(wait) => {}
                next = self.catalog.resynced() => {
                    wait = next;

                    continue;
                }
                Ok(()) = signed_in.changed() => self.catalog.wake(),
            }

            wait = self.fetch_catalog().await;
        }
    }

    pub(super) async fn fetch_catalog(&self) -> Duration {
        let (wait, refresh) = self.catalog.tick().await;

        if let Some(refresh) = refresh {
            if matches!(refresh.result, Ok((_, true))) {
                self.complete_catalog_game_entries().await;
                self.catalog_changed().await;
            }
        }

        wait
    }

    pub(super) async fn complete_catalog_game_entries(&self) {
        let campaigns = self.catalog.state.read().await.campaigns.clone();

        self.box_arts
            .remember_categories(campaigns.iter().flat_map(Campaign::played));
        let accounts = match self.store.accounts() {
            Ok(accounts) => accounts,
            Err(error) => {
                tracing::warn!(%error, "category entries not completed");

                return;
            }
        };

        for account in accounts {
            let _guard = self.account_settings.lock().await;

            if let Some(record) =
                complete_one_account_game_entries(&self.store, &account.id, &campaigns)
            {
                self.send_settings(&record.id, record.settings).await;
            }
        }
    }

    // ! Called with `account_settings` held: a running account gets the copies in the order they
    // were saved, the latest one winning, and the save never waits for the account.
    pub(super) async fn send_settings(&self, account_id: &str, settings: AccountSettings) {
        if let Some(handle) = self.accounts.lock().await.get(account_id) {
            handle.settings.send_replace(settings);
        }
    }

    pub async fn catalog_list(&self) -> CatalogResponse {
        CatalogResponse {
            campaigns: self.catalog.state.read().await.campaigns.clone(),
        }
    }

    // ! A campaign or badge link that only the account's own inventory carries (ended, not
    // crawled, or whose `link_url` differs from the catalogue's) is resolved from here first.
    pub async fn account_snapshot(&self, account_id: &str) -> Option<AccountSnapshot> {
        self.accounts
            .lock()
            .await
            .get(account_id)
            .map(|handle| handle.snapshot.borrow().clone())
    }
}
