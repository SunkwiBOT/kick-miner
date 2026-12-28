use super::*;
use crate::config::LocalApiSettings;
use miner_kit::view_state::{ViewState, ViewStateError, ViewStateUpdate};

impl Manager {
    pub(super) fn note_version(&self, version: &str) -> Result<()> {
        let previous = self.store.get_setting(LAST_RUN_VERSION_KEY)?;

        if previous.as_deref() != Some(version) {
            self.store.set_setting(LAST_RUN_VERSION_KEY, version)?;
        }

        let Some(previous) = previous.filter(|previous| previous != version) else {
            return Ok(());
        };

        let event = MinerEvent::new(
            "",
            "",
            EventKind::VersionUpdated,
            format!("Updated to {version} (from {previous})"),
        )
        .context(EventContext {
            version: Some(version.to_owned()),
            previous_version: Some(previous),
            ..EventContext::default()
        });

        record_event(&self.store, &self.events, event);

        Ok(())
    }

    pub(super) fn plan_star_prompt(&self) -> Result<()> {
        if self.store.get_setting(STAR_PROMPT_DONE_KEY)?.is_some() {
            return Ok(());
        }

        let first = match self
            .store
            .get_setting(FIRST_STARTED_KEY)?
            .and_then(|text| text.parse::<Timestamp>().ok())
        {
            Some(at) => at,
            None => {
                let now = Timestamp::now();
                self.store
                    .set_setting(FIRST_STARTED_KEY, &now.to_string())?;
                now
            }
        };

        *locked(&self.star_prompt_at) =
            Some(first + SignedDuration::from_secs(STAR_PROMPT_AFTER_HOURS * 3600));

        Ok(())
    }

    pub(super) fn dismiss_star_prompt(&self) -> Result<()> {
        self.store.set_setting(STAR_PROMPT_DONE_KEY, "1")?;
        *locked(&self.star_prompt_at) = None;
        self.changed.notify_waiters();

        Ok(())
    }

    pub(super) fn dismiss_whats_new(&self) -> Result<()> {
        let due = self
            .whats_new
            .seen(&self.store)
            .map_err(|error| Error::Storage(error.to_string()))?;

        if due {
            self.changed.notify_waiters();
        }

        Ok(())
    }

    pub fn welcome_done(&self) -> bool {
        self.welcome_done.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(super) fn dismiss_welcome(&self) -> Result<()> {
        self.store.set_setting(WELCOME_DONE_KEY, "1")?;
        self.welcome_done
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.changed.notify_waiters();

        Ok(())
    }

    pub fn view_state(&self) -> Result<ViewState> {
        self.view_states
            .read(&self.store)
            .map_err(|error| Error::Storage(error.to_string()))
    }

    pub fn update_view_state(&self, update: ViewStateUpdate) -> Result<()> {
        self.view_states
            .update(&self.store, update)
            .map_err(|error| match error {
                ViewStateError::Invalid => Error::InvalidRequest(error.to_string()),
                ViewStateError::Store(error) => Error::Storage(error.to_string()),
            })
    }

    pub fn clear_update(&self) {
        let shown = locked(&self.update_available).take();

        if shown.is_some() {
            self.changed.notify_waiters();
        }
    }

    pub fn update_checked(&self) {
        *locked(&self.update_checked_at) = Some(Timestamp::now());

        self.changed.notify_waiters();
    }

    pub fn note_failed_update(&self, version: &str) -> Result<()> {
        self.store.set_setting(UPDATE_FAILED_KEY, version)
    }

    pub fn take_failed_update(&self) -> Result<Option<String>> {
        let version = self.store.get_setting(UPDATE_FAILED_KEY)?;

        if version.is_some() {
            self.store.delete_setting(UPDATE_FAILED_KEY)?;
        }

        Ok(version)
    }

    // ! A refusal is said once, until the system accepts again.
    pub fn keep_awake_answered(&self, refused: bool) -> Result<()> {
        let said = self.store.get_setting(KEEP_AWAKE_REFUSED_KEY)?.is_some();

        match (refused, said) {
            (true, false) => {
                self.store.set_setting(KEEP_AWAKE_REFUSED_KEY, "1")?;

                let event = MinerEvent::new(
                    "",
                    "",
                    EventKind::Error,
                    "The system refuses to stay awake while accounts farm",
                )
                .context(EventContext {
                    notice: Some(Notice::KeepAwakeRefused),
                    ..EventContext::default()
                });

                record_event(&self.store, &self.events, event);

                Ok(())
            }
            (false, true) => self.store.delete_setting(KEEP_AWAKE_REFUSED_KEY),
            _ => Ok(()),
        }
    }

    pub fn update_event(version: &str) -> MinerEvent {
        MinerEvent::new(
            "",
            "",
            EventKind::UpdateAvailable,
            format!("Version {version} is available"),
        )
        .context(EventContext {
            version: Some(version.to_owned()),
            ..EventContext::default()
        })
    }

    pub fn announce_update(&self, update: &AvailableUpdate) -> Result<UpdateAnnouncement> {
        let mut told = locked(&self.update_told);
        let version = update.version.as_str();
        let shown = locked(&self.update_available).replace(update.clone());

        if shown.as_ref() != Some(update) {
            self.changed.notify_waiters();
        }

        if told.as_deref() == Some(version) {
            return Ok(UpdateAnnouncement::Known);
        }

        let announced = self.store.get_setting(UPDATE_ANNOUNCED_KEY)?.as_deref() == Some(version);

        if !announced {
            self.store.set_setting(UPDATE_ANNOUNCED_KEY, version)?;
            record_event(&self.store, &self.events, Self::update_event(version));
        }

        *told = Some(version.to_owned());

        Ok(if announced {
            UpdateAnnouncement::Reminder
        } else {
            UpdateAnnouncement::New
        })
    }

    pub async fn global_settings(&self) -> GlobalSettings {
        self.settings.read().await.clone()
    }

    pub async fn set_global_settings(self: &Arc<Self>, settings: GlobalSettings) -> Result<()> {
        self.save_global_settings(settings, None).await
    }

    // ! The desktop window's own, once its port is known to be free (or closed).
    pub async fn set_local_api(self: &Arc<Self>, local_api: LocalApiSettings) -> Result<()> {
        self.edit_local_api(|_| local_api).await
    }

    // ! The switch alone, the port and its reach kept: a server's dashboard, or the desktop
    // window closing its port.
    pub async fn set_local_api_enabled(self: &Arc<Self>, enabled: bool) -> Result<()> {
        self.edit_local_api(|current| LocalApiSettings { enabled, ..current })
            .await
    }

    async fn edit_local_api(
        self: &Arc<Self>,
        edit: impl FnOnce(LocalApiSettings) -> LocalApiSettings,
    ) -> Result<()> {
        let _one_save_at_a_time = self.global_settings.lock().await;
        let current = self.settings.read().await.clone();
        let settings = GlobalSettings {
            local_api: edit(current.local_api),
            ..current
        };

        settings.validate()?;
        self.store.save_global_settings(&settings)?;
        let enabled = settings.local_api.enabled;
        *self.settings.write().await = settings;
        self.changed.notify_waiters();

        // ! Switched off, every token's open stream ends at once, on every
        // server of the app, as if each token were revoked; the tokens stay.
        if !enabled {
            for token in self.local_api_tokens()? {
                let _ = self.token_revocations.send(token.id);
            }
        }

        Ok(())
    }

    // ! For an HTTP client: the desktop window's own settings stay as stored,
    // and where the miner connects or sends its events (proxies, notification
    // targets) is an admin's call, so is a weaker auto-lock: a narrower token
    // could otherwise point the miner at the local network.
    pub async fn set_global_settings_as(
        self: &Arc<Self>,
        settings: GlobalSettings,
        caller: SettingsCaller,
    ) -> Result<()> {
        self.save_global_settings(settings, Some(caller)).await
    }

    async fn save_global_settings(
        self: &Arc<Self>,
        settings: GlobalSettings,
        caller: Option<SettingsCaller>,
    ) -> Result<()> {
        settings.validate()?;

        let _one_save_at_a_time = self.global_settings.lock().await;

        let mut settings = settings;

        settings.default_proxy =
            crate::kick::http::trim_and_validate_proxy(&settings.default_proxy)?;
        settings.account_proxy =
            crate::kick::http::trim_and_validate_proxy(&settings.account_proxy)?;

        let current = self.settings.read().await.clone();

        // ! The local API port changes through its own commands only: a page's
        // stale copy of the whole settings never undoes one.
        settings.local_api = current.local_api;

        // ! Against the settings this save replaces, under its own lock.
        if let Some(caller) = caller {
            settings.keep_window_settings(&current);

            if !caller.admin
                && (!current.same_secrets(&settings) || settings.weakens_auto_lock(&current))
            {
                return Err(Error::MissingPermission(Permission::Admin.to_string()));
            }
        }

        // ! Only an address being changed: another setting saved never fails for it.
        if settings.notifications.webhook != current.notifications.webhook {
            self.notifier.check_webhook(&settings.notifications)?;
        }

        if settings.notifications.ntfy != current.notifications.ntfy {
            self.notifier.check_ntfy(&settings.notifications)?;
        }

        let http = if current.default_proxy != settings.default_proxy {
            Some(shared_http(&settings.default_proxy, &self.requests)?)
        } else {
            None
        };
        let account_clients = if current.account_proxy != settings.account_proxy {
            let route =
                match Some(settings.account_proxy.as_str()).filter(|proxy| !proxy.is_empty()) {
                    Some(proxy) => {
                        miner_kit::account::Route::proxy(crate::kick::http::parse_proxy(proxy)?)
                    }
                    None => miner_kit::account::Route::Direct,
                };

            Some((self.catalog.client.routed_client(&route)?, route))
        } else {
            None
        };

        self.reschedule_summary(
            &current.notifications.summary,
            &settings.notifications.summary,
        )?;
        self.store.save_global_settings(&settings)?;
        self.notifier.update(&settings);
        self.drop_ready
            .send_replace(settings.notifications.drop_ready);
        self.quiet_hours.send_replace(settings.quiet_window.clone());
        *self.settings.write().await = settings;

        // ! The default proxy below is swapped whatever happens to this one:
        // the settings are already saved, the accounts must follow them.
        let mut account_proxied = Ok(());

        if let Some((catalog_client, route)) = account_clients {
            self.catalog.client.use_client(catalog_client);
            account_proxied = self
                .site_account
                .set_route(route)
                .map_err(crate::account::failure);
        }

        if let Some(http) = http {
            *write_locked(&self.http) = Some(Arc::new(http));

            let ids: Vec<String> = self
                .store
                .accounts()?
                .into_iter()
                .filter(|a| a.settings.proxy.trim().is_empty())
                .map(|a| a.id)
                .collect();
            let restarts = ids.iter().map(|id| async move {
                if let Err(error) = self.respawn_account(id).await {
                    tracing::warn!(%error, account = %id, "account could not restart with the new proxy");
                }
            });

            join_all(restarts).await;
        }

        self.changed.notify_waiters();

        account_proxied
    }

    pub(super) fn log_logins(&self, account_ids: Option<&[String]>) -> Option<Vec<String>> {
        account_ids.map(|ids| {
            ids.iter()
                .filter_map(|id| self.store.account(id).ok().flatten().map(|a| a.login))
                .collect()
        })
    }
}
