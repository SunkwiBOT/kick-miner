use super::*;

impl Manager {
    pub(super) async fn quiet_window_now(&self) -> bool {
        let settings = self.settings.read().await;

        settings.quiet_window.active_at(Timestamp::now())
    }

    // ! It waits for nothing else, so that its own silence is a sleep, on every system.
    pub(super) async fn sleep_loop(self: Arc<Self>) {
        let mut tick = tokio::time::interval(SLEEP_TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break,
                _ = tick.tick() => self.sleeps.look(),
            }
        }
    }

    pub(super) async fn pause_loop(self: Arc<Self>) {
        let mut tick = tokio::time::interval(PAUSE_TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break,
                _ = tick.tick() => {
                    self.resume_due_accounts().await;
                    self.sync_quiet_window().await;
                }
            }
        }
    }

    // ! Checked on every tick, not only at startup: the app can run for days
    // without a settings change, and a scheduled pause must still lift itself.
    pub(super) async fn resume_due_accounts(&self) {
        let now = Timestamp::now();
        let records = match self.store.accounts() {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(%error, "accounts not read for the pause scheduler");
                return;
            }
        };

        for record in records {
            if record
                .settings
                .paused_until
                .is_some_and(|until| now >= until)
            {
                if let Err(error) = self
                    .change_pause(&record.id, None, record.settings.paused_until)
                    .await
                {
                    tracing::warn!(account_id = %record.id, %error, "a scheduled pause was not cleared");
                }
            }
        }
    }

    // ! Only an edge reaches the accounts, through the state they follow; an account spawned
    // later reads it as it starts. A journal line is written for each account then.
    pub(super) async fn sync_quiet_window(&self) {
        let now = Timestamp::now();
        let active = self.quiet_window_now().await;
        let transitioned = self
            .quiet_window
            .send_if_modified(|stored| std::mem::replace(stored, active) != active);

        if !transitioned {
            return;
        }

        let ids: Vec<String> = self.accounts.lock().await.keys().cloned().collect();

        for id in &ids {
            let Ok(Some(record)) = self.store.account(id) else {
                continue;
            };

            let individually_paused = record
                .settings
                .paused_until
                .is_some_and(|until| now < until);

            if !record.settings.enabled || individually_paused {
                continue;
            }

            if active {
                self.emit_pause_event(id, &record.login, PauseReason::QuietWindow, None);
            } else {
                self.emit_resume_event(id, &record.login);
            }
        }
    }

    pub async fn pause_account(&self, account_id: &str, until: Option<Timestamp>) -> Result<()> {
        validate_pause_until(until, Timestamp::now())?;
        self.set_paused_until(account_id, until).await
    }

    pub async fn pause_all_accounts(&self, until: Option<Timestamp>) -> Result<()> {
        validate_pause_until(until, Timestamp::now())?;

        let mut failed = Vec::new();

        for record in self.store.accounts()? {
            if let Err(error) = self.set_paused_until(&record.id, until).await {
                tracing::warn!(account_id = %record.id, %error, "account not paused");
                failed.push(record.login);
            }
        }

        if failed.is_empty() {
            Ok(())
        } else {
            Err(Error::Storage(format!(
                "{} account(s) not paused: {}",
                failed.len(),
                failed.join(", ")
            )))
        }
    }

    // ! Only `enabled`, never the whole settings object: a caller with
    // a stale cached copy (Home Assistant's mining switch) must not
    // resurrect or clobber anything else changed since its last read.
    pub async fn set_account_enabled(&self, account_id: &str, enabled: bool) -> Result<()> {
        let _guard = self.account_settings.lock().await;

        let record = self
            .store
            .account(account_id)?
            .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;
        let mut settings = record.settings;

        settings.enabled = enabled;
        self.store.save_account_settings(account_id, &settings)?;
        self.send_settings(account_id, settings).await;

        self.changed.notify_waiters();

        Ok(())
    }

    pub(super) async fn set_paused_until(
        &self,
        account_id: &str,
        until: Option<Timestamp>,
    ) -> Result<()> {
        self.change_pause(account_id, until, None).await
    }

    // ! `expired`: the deadline the scheduler saw pass. Read again under the
    // lock, a pause changed since (lengthened, ended by hand) is left alone,
    // with nothing told.
    pub(super) async fn change_pause(
        &self,
        account_id: &str,
        until: Option<Timestamp>,
        expired: Option<Timestamp>,
    ) -> Result<()> {
        let (login, was_paused, enabled) = {
            let _guard = self.account_settings.lock().await;

            let record = self
                .store
                .account(account_id)?
                .ok_or_else(|| Error::UnknownAccount(account_id.to_owned()))?;
            let mut settings = record.settings;

            if expired.is_some() && settings.paused_until != expired {
                return Ok(());
            }
            // ! Not compared against `now`: a scheduled pause whose deadline just
            // passed is still a pause to resume from, not a no-op, or the auto
            // clear in `resume_due_accounts` would silently lose its event.
            let was_paused = settings.paused_until.is_some();
            let enabled = settings.enabled;

            settings.paused_until = until;
            self.store.save_account_settings(account_id, &settings)?;
            self.send_settings(account_id, settings).await;

            (record.login, was_paused, enabled)
        };

        let resumed = until.is_none() && was_paused && enabled && !self.quiet_window_now().await;

        match until {
            Some(until) => {
                self.emit_pause_event(account_id, &login, PauseReason::Scheduled, Some(until))
            }
            // ! Only when this clear actually resumes mining: the manual
            // switch or the quiet window can still keep the account paused,
            // which emits its own Resumed event once it lifts.
            None if resumed => self.emit_resume_event(account_id, &login),
            None => {}
        }

        self.changed.notify_waiters();

        Ok(())
    }

    pub(super) fn emit_pause_event(
        &self,
        account_id: &str,
        login: &str,
        reason: PauseReason,
        until: Option<Timestamp>,
    ) {
        let event = MinerEvent::new(
            account_id,
            login,
            EventKind::Paused,
            format!("{login} paused"),
        )
        .context(EventContext {
            pause_reason: Some(reason),
            pause_until: until,
            ..EventContext::default()
        });

        record_event(&self.store, &self.events, event);
    }

    pub(super) fn emit_resume_event(&self, account_id: &str, login: &str) {
        let event = MinerEvent::new(
            account_id,
            login,
            EventKind::Resumed,
            format!("{login} resumed"),
        );

        record_event(&self.store, &self.events, event);
    }
}
