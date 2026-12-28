// ! The vault: lock, unlock, app password and key switch.

use super::*;

impl Manager {
    // ! The dashboard's password was kept in the data folder: once, for good.
    pub fn note_password_kept(&self) -> Result<()> {
        self.store.note_password_kept()
    }

    pub fn in_use(&self) -> Result<bool> {
        self.store.in_use()
    }

    pub fn account_count(&self) -> Result<usize> {
        Ok(self.store.accounts()?.len())
    }

    pub async fn vault_status(&self) -> VaultStatus {
        VaultStatus {
            mode: self.store.vault_mode().unwrap_or(VaultMode::KeyFile),
            unlocked: read_locked(&self.vault).is_some(),
        }
    }

    pub async fn unlock(self: &Arc<Self>, passphrase: &str) -> Result<()> {
        let _one_change_at_a_time = self.vault_change.write().await;

        if read_locked(&self.vault).is_some() {
            return Ok(());
        }

        let vault = self.open_with_passphrase(passphrase).await?;

        *write_locked(&self.vault) = Some(vault);
        self.activate_site_account().await;
        self.spawn_all_accounts().await;
        self.changed.notify_waiters();

        Ok(())
    }

    pub async fn set_passphrase(
        self: &Arc<Self>,
        current: Option<&str>,
        next: Option<&str>,
    ) -> Result<()> {
        if self.installation.kind.is_server() {
            return Err(Error::NotSupported);
        }

        let _one_change_at_a_time = self.vault_change.write().await;

        // ! Only `None` removes the password: a blank one would silently
        // switch the vault back to the key file.
        if next.is_some_and(|passphrase| passphrase.trim().chars().count() < PASSPHRASE_MIN_CHARS) {
            return Err(Error::InvalidRequest("passphrase too short".to_owned()));
        }

        let mode = self.store.vault_mode()?;

        if mode == VaultMode::KeyFile && next.is_none() {
            return Err(Error::InvalidRequest(
                "no app password to remove".to_owned(),
            ));
        }

        let current_vault = match mode {
            VaultMode::KeyFile => {
                Vault::from_key_file(&self.store.dir, !self.store.has_sealed_rows()?)?
            }
            VaultMode::Passphrase => {
                self.open_with_passphrase(current.unwrap_or_default())
                    .await?
            }
        };

        let unlocked = read_locked(&self.vault).is_some();

        if !unlocked {
            return Err(Error::VaultLocked);
        }

        // ! Running accounts and a token import hold the old key: a credential
        // or a sealed setting they save during the rekey would be sealed with
        // it, then unreadable.
        self.cancel_import_tokens().await;
        self.stop_all_accounts().await;

        let switched = self.switch_vault(&current_vault, next).await;

        self.spawn_all_accounts().await;
        self.changed.notify_waiters();

        switched
    }

    pub(super) async fn open_with_passphrase(&self, passphrase: &str) -> Result<Vault> {
        let _one_at_a_time = self.deriving.lock().await;

        if self.wrong_passphrases().paused(tokio::time::Instant::now()) {
            return Err(Error::TooManyAttempts);
        }

        let store = self.store.clone();
        let passphrase = Zeroizing::new(passphrase.to_owned());
        let opened = tokio::task::spawn_blocking(move || store.unlock_with_passphrase(&passphrase))
            .await
            .map_err(|_| Error::Storage("the key derivation stopped".to_owned()))?;

        match &opened {
            Ok(_) => self
                .wrong_passphrases()
                .record(true, tokio::time::Instant::now()),
            Err(Error::WrongPassphrase) => self
                .wrong_passphrases()
                .record(false, tokio::time::Instant::now()),
            Err(_) => {}
        }

        opened
    }

    pub(super) fn wrong_passphrases(&self) -> std::sync::MutexGuard<'_, WrongPassphrases> {
        locked(&self.wrong_passphrases)
    }

    // ! Kept exactly as typed: unlocking compares it as typed too.
    pub(super) async fn switch_vault(&self, current: &Vault, next: Option<&str>) -> Result<()> {
        let (next_vault, mode, salt) = match next {
            Some(passphrase) => {
                let salt = random_salt();
                let vault = {
                    let _one_at_a_time = self.deriving.lock().await;
                    let passphrase = Zeroizing::new(passphrase.to_owned());
                    let salt = salt.clone();

                    tokio::task::spawn_blocking(move || Vault::from_passphrase(&passphrase, &salt))
                        .await
                        .map_err(|_| Error::Storage("the key derivation stopped".to_owned()))??
                };

                (vault, VaultMode::Passphrase, Some(salt))
            }
            None => {
                miner_kit::vault::remove_key_file(&self.store.dir);

                (
                    Vault::from_key_file(&self.store.dir, true)?,
                    VaultMode::KeyFile,
                    None,
                )
            }
        };
        // ! Held across the rekey: the kick-alerts.com session may save a
        // refreshed token meanwhile, and must seal it with the key the
        // database ends up with.
        let mut vault = write_locked(&self.vault);

        self.store
            .rekey(current, &next_vault, mode, salt.as_deref())?;
        *vault = Some(next_vault);

        Ok(())
    }

    pub(super) async fn stop_all_accounts(&self) {
        let handles: Vec<AccountHandle> =
            self.accounts.lock().await.drain().map(|(_, h)| h).collect();

        for handle in &handles {
            self.keep_stats(handle);
        }

        join_all(handles.into_iter().map(stop_task)).await;
    }

    // ! Only with a passphrase: a key-file vault would reopen by itself.
    pub async fn lock(&self) -> Result<()> {
        if self.installation.kind.is_server() {
            return Err(Error::NotSupported);
        }

        let _one_change_at_a_time = self.vault_change.write().await;

        if self.store.vault_mode()? != VaultMode::Passphrase {
            return Err(Error::PassphraseRequired);
        }

        // ! No result screen survives a lock: dropped outright rather than
        // left `Cancelled` with nothing open to show it.
        self.dismiss_import_tokens().await;
        self.stop_all_accounts().await;
        // ! Before the key goes: the last stats leave, and a token refreshed
        // meanwhile is still sealed.
        self.site_account.deactivate().await;
        *write_locked(&self.vault) = None;
        let _ = self.webhook_changes.send(WebhookChange::All);
        self.changed.notify_waiters();

        Ok(())
    }

    pub(super) fn http(&self) -> Result<Arc<KickHttp>> {
        read_locked(&self.http)
            .clone()
            .ok_or(Error::ProxyUnreadable)
    }

    pub(super) fn vault(&self) -> Result<Vault> {
        read_locked(&self.vault).clone().ok_or(Error::VaultLocked)
    }

    // ! Shared hold of the vault for one write or one account start: a lock or
    // a key switch waits for it, then no copy of the old key writes after
    // them. A background job waits for it under its own cancel, which those
    // two use before anything else.
    pub(super) async fn vault_user(
        &self,
        cancel: Option<&CancellationToken>,
    ) -> Option<tokio::sync::RwLockReadGuard<'_, ()>> {
        match cancel {
            Some(cancel) => tokio::select! { biased;
                () = cancel.cancelled() => None,
                gate = self.vault_change.read() => Some(gate),
            },
            None => Some(self.vault_change.read().await),
        }
    }
}
