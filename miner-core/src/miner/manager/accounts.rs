// ! Each account's task, settings, order and removal.

use super::*;

use miner_kit::chosen_avatar::Drawing;

impl Manager {
    pub(super) async fn spawn_all_accounts(self: &Arc<Self>) {
        let Ok(vault) = self.vault() else {
            return;
        };
        let records = match self.store.accounts_with_status() {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(%error, "no account could start");

                return;
            }
        };

        for (record, proxy_unreadable) in records {
            if proxy_unreadable {
                self.emit_pause_event(
                    &record.id,
                    &record.login,
                    PauseReason::UnreadableProxy,
                    None,
                );
            }

            let restart = self.restart_lock(&record.id);
            let _one_at_a_time = restart.lock().await;

            if let Err(error) = self.spawn_account(&record.id, &vault).await {
                tracing::warn!(%error, "account could not start");
            }
        }
    }

    // ! The record is read and the task registered under `account_settings`:
    // a save made meanwhile lands either in the settings it starts with or,
    // through `send_settings`, in the running task.
    pub(super) async fn spawn_account(
        self: &Arc<Self>,
        account_id: &str,
        vault: &Vault,
    ) -> Result<()> {
        let _settings = self.account_settings.lock().await;
        let mut accounts = self.accounts.lock().await;

        if accounts.contains_key(account_id) {
            return Ok(());
        }

        let (record, proxy_unreadable) = self
            .store
            .account_with_status(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;
        // ! Its own proxy set but unreadable: no task, so no switch turned on
        // later sends it out on another address.
        let started = if proxy_unreadable {
            Err(Error::ProxyUnreadable)
        } else {
            self.start_task(record, vault).await
        };

        match started {
            Ok(handle) => {
                self.start_failures().remove(account_id);
                accounts.insert(account_id.to_owned(), handle);

                Ok(())
            }
            Err(error) => {
                self.start_failures()
                    .insert(account_id.to_owned(), error.clone());

                Err(error)
            }
        }
    }

    pub(super) async fn start_task(
        self: &Arc<Self>,
        record: AccountRecord,
        vault: &Vault,
    ) -> Result<AccountHandle> {
        let credential = self.started_credential(&record.id, vault)?;
        let proxy = self.effective_proxy(&record.settings.proxy).await?;
        // ! Never without the proxy: the account would reach Kick from the
        // real address.
        let http = proxied_http(proxy.as_deref(), &self.requests)?;
        let stats = locked(&self.carried_stats)
            .remove(&record.id)
            .unwrap_or_default();
        let spread_rank = self.store.creation_rank(&record.id).unwrap_or(0);
        let context = AccountContext {
            store: self.store.clone(),
            http: Arc::new(http),
            catalog: self.catalog.state.clone(),
            box_arts: self.box_arts.clone(),
            spread_rank,
            events: self.events.clone(),
            stats,
            watch_intervals: Arc::new(WatchIntervalCache::new()),
            quiet_window: self.quiet_window.subscribe(),
            quiet_hours: self.quiet_hours.subscribe(),
            drop_ready: self.drop_ready.subscribe(),
            site_account: self.site_account.clone(),
            clock: miner_kit::clock::shared(),
            sleeps: self.sleeps.clone(),
            own_bets: miner_kit::predictions::own_bets::shared(),
            logs: self.logs.clone(),
        };
        let handle = account::spawn(record, credential, context);

        let mut watcher = handle.snapshot.clone();
        let this = self.clone();

        tokio::spawn(async move {
            while watcher.changed().await.is_ok() {
                this.changed.notify_waiters();
            }
        });

        Ok(handle)
    }

    pub(super) fn started_credential(&self, account_id: &str, vault: &Vault) -> Result<Credential> {
        self.store
            .load_credential(account_id, vault)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))
    }

    // ! A default proxy set but unreadable is no proxy to fall back from: an
    // account that would use it does not go out at all.
    pub(super) async fn effective_proxy(&self, account_proxy: &str) -> Result<Option<String>> {
        let own = account_proxy.trim();

        if !own.is_empty() {
            return Ok(Some(own.to_owned()));
        }

        if read_locked(&self.http).is_none() {
            return Err(Error::ProxyUnreadable);
        }

        let default = self.settings.read().await.default_proxy.trim().to_owned();

        Ok((!default.is_empty()).then_some(default))
    }

    pub(super) fn keep_stats(&self, handle: &AccountHandle) {
        let stats = handle.snapshot.borrow().stats.clone();

        locked(&self.carried_stats).insert(handle.id.clone(), stats);
    }

    pub(super) fn restart_lock(&self, account_id: &str) -> Arc<Mutex<()>> {
        locked(&self.restarts)
            .entry(account_id.to_owned())
            .or_default()
            .clone()
    }

    pub(super) async fn respawn_account(self: &Arc<Self>, account_id: &str) -> Result<()> {
        let _vault_user = self.vault_user(None).await;
        let vault = self.vault()?;
        let restart = self.restart_lock(account_id);
        let _one_at_a_time = restart.lock().await;

        // ! Taken out in its own statement: in an `if let` the lock would stay
        // held while the task stops, and every snapshot and command would wait.
        let running = self.accounts.lock().await.remove(account_id);

        if let Some(handle) = running {
            self.keep_stats(&handle);
            stop_task(handle).await;
        }

        self.spawn_account(account_id, &vault).await
    }

    pub(super) async fn catalog_changed(&self) {
        let accounts = self.accounts.lock().await;

        for handle in accounts.values() {
            let _ = handle.commands.try_send(AccountCommand::CatalogChanged);
        }
    }

    // ! The queue is waited on outside the lock: an account busy with a long
    // pass must not hold every snapshot and every other command.
    pub(super) async fn send_command(
        &self,
        account_id: &str,
        command: AccountCommand,
    ) -> Result<()> {
        let commands = self
            .accounts
            .lock()
            .await
            .get(account_id)
            .map(|handle| handle.commands.clone())
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;

        commands
            .send(command)
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))
    }

    pub async fn set_account_settings(
        self: &Arc<Self>,
        account_id: &str,
        settings: AccountSettings,
    ) -> Result<()> {
        self.set_account_settings_as(account_id, settings, SettingsCaller::ALL)
            .await
    }

    // ! Checked against the stored copy under the lock the save holds. For a
    // caller without `admin`, an account's proxy stays as stored: one that
    // may read it is refused a different one, one that gets it blank has the
    // stored value put back over whatever it submitted.
    pub async fn set_account_settings_as(
        self: &Arc<Self>,
        account_id: &str,
        settings: AccountSettings,
        caller: SettingsCaller,
    ) -> Result<()> {
        settings.validate()?;

        let mut settings = settings;

        settings.proxy = crate::kick::http::trim_and_validate_proxy(&settings.proxy)?;

        settings
            .channel_points
            .streamers
            .retain(|s| !s.login.trim().is_empty());

        for streamer in &mut settings.channel_points.streamers {
            streamer.login = crate::logins::normalize_login(&streamer.login)
                .ok_or_else(|| Error::InvalidStreamerLogin(streamer.login.clone()))?;
        }

        for channel in &mut settings.exclusions.channels {
            channel.login = crate::logins::normalize_login(&channel.login)
                .ok_or_else(|| Error::InvalidStreamerLogin(channel.login.clone()))?;
            channel.id.clone_from(&channel.login);
        }

        let mut seen = std::collections::HashSet::new();

        settings
            .channel_points
            .streamers
            .retain(|streamer| seen.insert(streamer.login.clone()));

        crate::config::dedup_category_entries(&mut settings.farm.priority_categories);

        let own = self
            .accounts
            .lock()
            .await
            .get(account_id)
            .and_then(|handle| handle.snapshot.borrow().own_channel.clone());

        let stored = {
            let _guard = self.account_settings.lock().await;

            let stored = self
                .store
                .account(account_id)?
                .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;

            settings
                .channel_points
                .keep_unsaid_limits(&stored.settings.channel_points);

            if !caller.admin {
                if caller.sees_secrets && settings.proxy != stored.settings.proxy {
                    return Err(Error::MissingPermission(Permission::Admin.to_string()));
                }

                settings.proxy.clone_from(&stored.settings.proxy);
            }

            // ! Before the checks below: a followed channel may take what the group setting turns on.
            let follows = self
                .follows_saved(
                    account_id,
                    &stored.settings.channel_points,
                    &mut settings.channel_points,
                )
                .await;

            if !caller.spends_points
                && settings
                    .channel_points
                    .widens_spending(&stored.settings.channel_points)
            {
                return Err(Error::MissingPermission(
                    Permission::PointsWrite.to_string(),
                ));
            }

            if !caller.claims_drops
                && settings.drops.auto_claim
                && !stored.settings.drops.auto_claim
            {
                return Err(Error::MissingPermission(Permission::DropsWrite.to_string()));
            }

            if let Some(own) = own
                .as_deref()
                .and_then(|own| own_channel_added(own, &stored.settings, &settings))
            {
                return Err(Error::OwnChannel(own));
            }

            // ! Only `PauseAccount`/`PauseAllAccounts` write this: a settings
            // save from the UI must not erase or resurrect a scheduled pause.
            settings.paused_until = stored.settings.paused_until;
            settings
                .dismissed_notices
                .clone_from(&stored.settings.dismissed_notices);

            self.follow_pinned_only(account_id, &stored.settings, &mut settings)?;
            self.store
                .save_settings_and_follows(account_id, &settings, follows.as_ref())?;

            if let Some(follows) = follows {
                self.follow_syncs.keep(account_id, follows);
            }

            if stored.settings.proxy == settings.proxy {
                self.send_settings(account_id, settings.clone()).await;
            }

            stored
        };

        // ! Out of `account_settings`: the restart takes the vault first, and
        // starts the task from the record just saved.
        if stored.settings.proxy != settings.proxy {
            self.respawn_account(account_id).await?;
        }

        if stored.settings.sync_account != settings.sync_account {
            self.site_account.wake_status();
        }

        if settings.channel_points.follow_sync.enabled {
            self.follow_syncs.wake();
        }

        self.changed.notify_waiters();

        Ok(())
    }

    // ! Saved and sent only when it was not closed yet: a second close changes nothing.
    pub async fn dismiss_notice(&self, account_id: &str, notice: NoticeKey) -> Result<()> {
        let _guard = self.account_settings.lock().await;

        let record = self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;
        let mut settings = record.settings;

        if settings.dismissed_notices.insert(notice) {
            self.store.save_account_settings(account_id, &settings)?;
            self.send_settings(account_id, settings).await;
            self.changed.notify_waiters();
        }

        Ok(())
    }

    pub fn set_account_nickname(&self, account_id: &str, nickname: Option<&str>) -> Result<()> {
        let nickname = miner_kit::nickname::normalized(nickname)
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;

        self.store
            .save_account_nickname(account_id, nickname.as_deref())?;
        self.changed.notify_waiters();

        Ok(())
    }

    pub fn set_account_avatar(&self, account_id: &str, seed: Option<&str>) -> Result<()> {
        if let Some(seed) = seed {
            Drawing::new(seed).map_err(|error| Error::InvalidRequest(error.to_string()))?;
        }

        self.store.save_account_avatar(account_id, seed)?;
        self.changed.notify_waiters();

        Ok(())
    }

    pub async fn reorder_accounts(&self, ids: &[String]) -> Result<()> {
        self.store.reorder_accounts(ids)?;
        self.changed.notify_waiters();
        Ok(())
    }

    // ! Kick revokes OAuth tokens of registered apps only, never the
    // kick.com web session the miner holds: removing the account only
    // drops its stored session here.
    pub async fn remove_account(&self, account_id: &str) -> Result<()> {
        let restart = self.restart_lock(account_id);
        let _one_at_a_time = restart.lock().await;
        let running = self.accounts.lock().await.remove(account_id);

        if let Some(handle) = running {
            stop_task(handle).await;
        }

        self.requests.forget(account_id);

        let store = self.store.clone();
        let id = account_id.to_owned();

        blocking(move || store.delete_account(&id)).await?;

        if let Err(error) = self.view_states.forget_account(&self.store, account_id) {
            tracing::warn!(%error, "the removed account's page views could not be forgotten");
        }

        {
            let _guard = self.account_settings.lock().await;

            self.forget_pins(account_id);
        }

        self.recent().retain(|event| event.account_id != account_id);
        self.start_failures().remove(account_id);
        self.follow_syncs.forget(account_id);
        self.changed.notify_waiters();

        Ok(())
    }

    pub async fn refresh_account(&self, account_id: &str) -> Result<()> {
        self.send_command(account_id, AccountCommand::Refresh).await
    }

    pub async fn change_channel(&self, account_id: &str, channel_id: &str) -> Result<()> {
        let (reply, answer) = oneshot::channel();

        self.send_command(
            account_id,
            AccountCommand::ChangeChannel(channel_id.to_owned(), reply),
        )
        .await?;

        answer
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))?
    }

    pub async fn resume_betting(&self, account_id: &str, login: &str) -> Result<()> {
        let (reply, answer) = oneshot::channel();

        self.send_command(
            account_id,
            AccountCommand::ResumeBetting(login.to_owned(), reply),
        )
        .await?;

        answer
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))?
    }

    pub async fn restart_virtual_strategy(
        &self,
        account_id: &str,
        login: &str,
        strategy_id: &str,
    ) -> Result<()> {
        let (reply, answer) = oneshot::channel();

        self.send_command(
            account_id,
            AccountCommand::RestartVirtualStrategy {
                login: login.to_owned(),
                strategy_id: strategy_id.to_owned(),
                reply,
            },
        )
        .await?;

        answer
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))?
    }

    pub async fn refresh_inventory(&self, account_id: &str) -> Result<()> {
        let (reply, answer) = oneshot::channel();

        self.send_command(account_id, AccountCommand::RefreshInventory(reply))
            .await?;

        answer
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))?
    }

    pub async fn claim_drop(&self, account_id: &str, instance: &str) -> Result<()> {
        let (reply, answer) = oneshot::channel();

        self.send_command(
            account_id,
            AccountCommand::ClaimDrop(instance.to_owned(), reply),
        )
        .await?;

        answer
            .await
            .map_err(|_| Error::UnknownAccount(account_id.to_owned()))?
    }
}

// ! The account's own channel (its slug, read from its session by its running task) added by this
// save; one already stored stays, never watched.
pub(super) fn own_channel_added(
    own: &str,
    stored: &AccountSettings,
    settings: &AccountSettings,
) -> Option<String> {
    let listed = |list: &AccountSettings| {
        list.channel_points
            .streamers
            .iter()
            .any(|streamer| streamer.login.eq_ignore_ascii_case(own))
    };

    (listed(settings) && !listed(stored)).then(|| own.to_owned())
}
