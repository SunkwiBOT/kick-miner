use super::*;
use miner_kit::feed::refresh_interval;

impl Manager {
    // ! What any client may see: the full snapshot, or while the app
    // password locks the vault only what the lock screen needs (no account,
    // event, campaign, proxy or notification secret). A lock between the two
    // reads leaves the full snapshot with a locked vault: it is reduced too.
    pub async fn visible_snapshot(&self) -> Result<Snapshot> {
        if self.vault_status().await.unlocked {
            let snapshot = self.snapshot().await?;

            if snapshot.vault.unlocked {
                return Ok(snapshot);
            }
        }

        Ok(self.locked_snapshot().await)
    }

    pub(super) async fn locked_snapshot(&self) -> Snapshot {
        let settings = self.global_settings().await;
        let vault = self.vault_status().await;

        Snapshot {
            version: crate::VERSION.to_owned(),
            install_kind: self.installation.kind,
            public_dashboard: self.notifier.public_dashboard(),
            binary_asset: None,
            home_assistant_slug: None,
            build: None,
            update_available: None,
            update_checked_at: None,
            star_prompt: false,
            whats_new_since: None,
            welcome_done: self.welcome_done(),
            accounts: Vec::new(),
            catalog: CatalogView::default(),
            quiet_window_active: false,
            history_retention_days: None,
            settings: GlobalSettings {
                language: settings.language,
                time_zone: settings.time_zone,
                date_format: settings.date_format,
                clock_format: settings.clock_format,
                ..GlobalSettings::default()
            },
            vault: VaultStatus {
                unlocked: false,
                ..vault
            },
            recent_events: Vec::new(),
            import: None,
            limits: CoreLimits::CURRENT,
            import_default_patch: AccountSettingsPatch::defaults(),
            new_streamer: crate::config::StreamerSettings::default(),
            new_strategy: miner_kit::predictions::strategies::BetStrategy::default(),
            kick_login: KickMarker {},
            site_account: AccountView::default(),
            site_url: crate::account::site_address(),
        }
    }

    // ! What every account shows, its task's status or why it has none: the window and the
    // live status sent to the site read it alike.
    pub(super) fn shown_status(
        &self,
        settings: &GlobalSettings,
        unlocked: bool,
        now: Timestamp,
    ) -> ShownStatus {
        ShownStatus {
            quiet_window_active: settings.quiet_window.active_at(now),
            unlocked,
            start_failures: self
                .start_failures()
                .iter()
                .map(|(id, error)| (id.clone(), error.code()))
                .collect(),
            now,
        }
    }

    pub async fn snapshot(&self) -> Result<Snapshot> {
        let records = self.store.accounts()?;
        let vault = self.vault_status().await;
        let settings = self.settings.read().await.clone();
        let now = Timestamp::now();
        let shown = self.shown_status(&settings, vault.unlocked, now);
        let quiet_window_active = shown.quiet_window_active;
        let history_retention_days = settings.history_retention.days();
        let accounts_lock = self.accounts.lock().await;
        let accounts: Vec<AccountSnapshot> = records
            .iter()
            .map(|record| match accounts_lock.get(&record.id) {
                // ! The stored settings, not the task's: it applies a change only after its
                // current pass, and a snapshot taken in between would show the old value (a
                // Pause flipping back).
                Some(handle) => {
                    let mut account = handle.snapshot.borrow().clone();

                    account.settings = record.settings.clone();
                    account.nickname = record.nickname.clone();
                    account.chosen_avatar = record.chosen_avatar();
                    account.source = record.source;
                    account.capacity = crate::scheduler::capacity(
                        &account.settings,
                        account.slots.iter().map(|slot| &slot.purpose),
                    );
                    account.status = shown.task_status(account.status, &account.settings);
                    account.state = account.status.state(account.problem);

                    account
                }
                None => {
                    let (status, problem) = shown.taskless(&record.id);

                    AccountSnapshot {
                        id: record.id.clone(),
                        login: record.login.clone(),
                        own_channel: None,
                        display_name: record.display_name.clone(),
                        nickname: record.nickname.clone(),
                        chosen_avatar: record.chosen_avatar(),
                        source: record.source,
                        avatar_url: record.avatar_url.clone(),
                        settings: record.settings.clone(),
                        status,
                        problem,
                        failing_read: None,
                        state: status.state(problem),
                        slots: vec![],
                        capacity: crate::scheduler::capacity(&record.settings, []),
                        queue: vec![],
                        left_out: vec![],
                        streamers: vec![],
                        strategy_results: vec![],
                        progress: vec![],
                        other_campaigns: vec![],
                        gamification: Default::default(),
                        refused_claims: vec![],
                        drop_dates: Default::default(),
                        inventory_read_at: None,
                        next_inventory_refresh_at: None,
                        stats: Default::default(),
                        updated_at: Timestamp::now(),
                        // ! Set right below, for every account alike.
                        duplicate_elsewhere: false,
                        farm_rows_set_aside: Vec::new(),
                        pinned_rules: None,
                        follow_sync: Default::default(),
                    }
                }
            })
            .collect();

        drop(accounts_lock);

        let mut accounts = accounts;
        let elsewhere = self.site_account.elsewhere();

        let pinned_rules = self.pinned_rules();
        let mut set_aside = self.rows_set_aside();

        for account in &mut accounts {
            account.duplicate_elsewhere = is_duplicate_elsewhere(&account.id, &elsewhere);
            account.farm_rows_set_aside = set_aside.remove(&account.id).unwrap_or_default();
            account.pinned_rules = pinned_rules
                .get(&account.id)
                .and_then(|before| before.told_to(account));
            account.follow_sync = self.follow_syncs.view(&account.id);
        }

        let catalog = self.catalog.state.read().await;
        let catalog_interval = refresh_interval(&*catalog).as_secs();
        let mut recent_events: Vec<MinerEvent> = self.recent().iter().cloned().collect();

        for event in &mut recent_events {
            if let Some(account) = records.iter().find(|r| r.id == event.account_id) {
                event.account_login = account.login.clone();
            }
        }

        let update_available = locked(&self.update_available).clone();
        let update_checked_at = *locked(&self.update_checked_at);
        let star_prompt = locked(&self.star_prompt_at).is_some_and(|at| Timestamp::now() >= at);
        let binary_asset = (self.installation.kind == InstallKind::Server)
            .then(crate::api::binary_asset_arch)
            .flatten()
            .map(|arch| BinaryAsset {
                prefix: BINARY_ASSET_PREFIX.to_owned(),
                arch: arch.to_owned(),
            });

        Ok(Snapshot {
            version: crate::VERSION.to_owned(),
            install_kind: self.installation.kind,
            public_dashboard: self.notifier.public_dashboard(),
            binary_asset,
            home_assistant_slug: self.installation.home_assistant_slug.clone(),
            build: None,
            update_available,
            update_checked_at,
            star_prompt,
            whats_new_since: self.whats_new.since(),
            welcome_done: self.welcome_done(),
            accounts,
            quiet_window_active,
            catalog: CatalogView {
                read_at: catalog.read_at,
                updated_at: catalog.updated_at,
                fetched_at: catalog.fetched_at,
                problem: catalog.problem,
                interval_seconds: catalog_interval,
                cadence_seconds: Catalog::REFRESH_INTERVAL.as_secs(),
            },
            settings,
            history_retention_days,
            vault,
            recent_events,
            import: self.import_status().await,
            limits: CoreLimits::CURRENT,
            import_default_patch: AccountSettingsPatch::defaults(),
            new_streamer: crate::config::StreamerSettings::default(),
            new_strategy: miner_kit::predictions::strategies::BetStrategy::default(),
            kick_login: KickMarker {},
            site_account: self.site_account.view(),
            site_url: crate::account::site_address(),
        })
    }

    pub async fn execute(self: &Arc<Self>, command: Command) -> Result<()> {
        match command {
            Command::CancelImportTokens {} => self.cancel_import_tokens().await,
            Command::DismissImportTokens {} => self.dismiss_import_tokens().await,
            Command::DismissStarPrompt {} => self.dismiss_star_prompt()?,
            Command::DismissWhatsNew {} => self.dismiss_whats_new()?,
            Command::DismissWelcome {} => self.dismiss_welcome()?,
            Command::RemoveAccount { account_id } => self.remove_account(&account_id).await?,
            Command::SetAccountSettings {
                account_id,
                settings,
            } => self.set_account_settings(&account_id, settings).await?,
            Command::ReorderAccounts { account_ids } => self.reorder_accounts(&account_ids).await?,
            Command::SetGlobalSettings { settings } => self.set_global_settings(settings).await?,
            Command::RefreshAccount { account_id } => self.refresh_account(&account_id).await?,
            Command::RefreshInventory { account_id } => self.refresh_inventory(&account_id).await?,
            Command::SyncFollows { account_id } => self.sync_follows(&account_id).await?,
            Command::ClaimDrop {
                account_id,
                drop_instance_id,
            } => self.claim_drop(&account_id, &drop_instance_id).await?,
            Command::SetPassphrase { current, next } => {
                self.set_passphrase(current.as_deref(), next.as_deref())
                    .await?
            }
            Command::Unlock { passphrase } => self.unlock(&passphrase).await?,
            Command::Lock {} => self.lock().await?,
            Command::PauseAccount { account_id, until } => {
                self.pause_account(&account_id, until).await?
            }
            Command::PauseAllAccounts { until } => self.pause_all_accounts(until).await?,
            Command::SetAccountMiningEnabled {
                account_id,
                enabled,
            } => self.set_account_enabled(&account_id, enabled).await?,
            Command::SetAccountNickname {
                account_id,
                nickname,
            } => self.set_account_nickname(&account_id, nickname.as_deref())?,
            Command::SetAccountAvatar { account_id, seed } => {
                self.set_account_avatar(&account_id, seed.as_deref())?
            }
            Command::ChangeChannel {
                account_id,
                channel_id,
            } => self.change_channel(&account_id, &channel_id).await?,
            Command::ResumeBetting { account_id, login } => {
                self.resume_betting(&account_id, &login).await?
            }
            Command::RestartVirtualStrategy {
                account_id,
                strategy_id,
            } => {
                self.restart_virtual_strategy(&account_id, &strategy_id)
                    .await?
            }
            Command::DismissNotice { account_id, notice } => {
                self.dismiss_notice(&account_id, notice).await?
            }
            Command::CancelAccountSignIn {} => self.site_account.cancel_sign_in(),
            Command::SignOutAccount {} => self
                .site_account
                .sign_out()
                .await
                .map_err(crate::account::failure)?,
            Command::SetMinerName { name } => self
                .site_account
                .set_miner_name(name.as_deref())
                .map_err(|error| Error::InvalidRequest(error.to_string()))?,
        }

        Ok(())
    }
}

pub(super) struct ShownStatus {
    quiet_window_active: bool,
    unlocked: bool,
    start_failures: HashMap<String, ErrorCode>,
    now: Timestamp,
}

impl ShownStatus {
    // ! A pause the task has not applied yet already reads paused, a resume it has not applied
    // yet (its first pass can take long) reads starting; a lost sign-in stays shown.
    pub(super) fn task_status(
        &self,
        status: AccountStatus,
        settings: &AccountSettings,
    ) -> AccountStatus {
        let paused = !settings.enabled
            || self.quiet_window_active
            || settings.paused_until.is_some_and(|until| self.now < until);

        match status {
            AccountStatus::LoginRequired => status,
            _ if paused => AccountStatus::Paused,
            AccountStatus::Paused => AccountStatus::Starting,
            _ => status,
        }
    }

    // ! An account with no task: the vault is locked, it failed to start, or it is starting.
    // Only a credential the task could not use asks for a new sign-in: a refused proxy is
    // fixed in the settings.
    pub(super) fn taskless(&self, id: &str) -> (AccountStatus, Option<ErrorCode>) {
        match (self.unlocked, self.start_failures.get(id)) {
            (false, _) => (AccountStatus::LoginRequired, Some(ErrorCode::VaultLocked)),
            (true, Some(ErrorCode::InvalidProxy)) => {
                (AccountStatus::Idle, Some(ErrorCode::InvalidProxy))
            }
            (true, Some(code)) => (AccountStatus::LoginRequired, Some(*code)),
            (true, None) => (AccountStatus::Starting, None),
        }
    }
}

// ! This account's own id (never the site's `platformAccountId`, the same string
// `live_account` sends it as) among the site's cross-installation notices.
fn is_duplicate_elsewhere(
    account_id: &str,
    elsewhere: &[miner_kit::account::status::ElsewhereNotice],
) -> bool {
    elsewhere
        .iter()
        .any(|notice| notice.platform_account_id == account_id)
}
