// ! Signing an account in, through the platform or a pasted token.

use super::*;

impl Manager {
    // ! Read-only: a line the user is still editing is checked without
    // touching any account or credential.
    pub async fn check_pasted_token(self: &Arc<Self>, token: &str) -> Result<TokenCheck> {
        let _single_flight = single_flight(&self.check_token_busy)?;

        within_token_line_max(token)?;

        let token = crate::kick::auth::parse_pasted_session(token)?;
        let http = self.http()?;
        let session = crate::kick::auth::submitted_session(&http, &token).await?;
        let user_id = session.user_id.to_string();
        let already_added = self.store.account(&user_id)?.is_some();

        Ok(TokenCheck {
            login: session.username.clone(),
            display_name: session.username,
            avatar_url: session.avatar_url,
            already_added,
        })
    }

    // ! Shared by the desktop window sign-in and a pasted/extension
    // session: both end in the same account record, credential and
    // "signed in" event. `source` always applies (see the field's own
    // comment); `new_account` only matters when no account exists yet,
    // `existing_patch` only when one does and asks to apply a patch over it.
    pub(super) async fn finish_login(
        self: &Arc<Self>,
        session: crate::kick::auth::Session,
        token: String,
        outcome: LoginOutcome<'_>,
        cancel: &CancellationToken,
    ) -> Result<Option<SignedIn>> {
        let Some((signed_in, record)) = self.save_login(session, token, outcome, cancel).await?
        else {
            return Ok(None);
        };
        let (kind, message) = if signed_in.refreshed {
            (EventKind::LoginRefreshed, "sign-in refreshed")
        } else {
            (EventKind::LoginCompleted, "signed in")
        };
        let event = MinerEvent::new(
            &record.id,
            &record.login,
            kind,
            format!("{} {message}", record.login),
        )
        .context(EventContext {
            account_name: Some(record.display_name),
            account_avatar: record.avatar_url,
            ..EventContext::default()
        });

        record_event(&self.store, &self.events, event);

        Ok(Some(signed_in))
    }

    pub(super) async fn save_login(
        self: &Arc<Self>,
        session: crate::kick::auth::Session,
        token: String,
        outcome: LoginOutcome<'_>,
        cancel: &CancellationToken,
    ) -> Result<Option<(SignedIn, AccountRecord)>> {
        let Some(_vault_user) = self.vault_user(Some(cancel)).await else {
            return Ok(None);
        };
        // ! The current key, not one copied when the flow began.
        let vault = self.vault()?;
        let id = session.user_id.to_string();
        let restart = self.restart_lock(&id);
        let _one_at_a_time = restart.lock().await;

        // ! A re-login replaces the running task, stopped first: it still
        // holds the old session.
        let running = self.accounts.lock().await.remove(&id);

        if let Some(handle) = running {
            self.keep_stats(&handle);
            stop_task(handle).await;
        }

        let saved = {
            // ! Read after the old task stopped: a pause or a save made
            // meanwhile is kept.
            let _settings = self.account_settings.lock().await;

            self.signed_in_record(&session, outcome)
                .and_then(|(record, refreshed)| {
                    let credential = Credential {
                        token,
                        identity: session,
                    };

                    self.store.save_signed_in(&record, &credential, &vault)?;

                    Ok((record, refreshed))
                })
        };
        // ! On a failed write nothing changed: the account that was running
        // runs again as it was.
        let started = self.spawn_account(&id, &vault).await;
        let (record, refreshed) = saved?;

        started?;

        Ok(Some((
            SignedIn {
                account_id: id,
                refreshed,
            },
            record,
        )))
    }

    fn signed_in_record(
        &self,
        session: &crate::kick::auth::Session,
        outcome: LoginOutcome<'_>,
    ) -> Result<(AccountRecord, bool)> {
        let id = session.user_id.to_string();
        let existing = self.store.account(&id)?;
        let position = self.store.accounts()?.len() as i64;
        let record = AccountRecord {
            id,
            login: session.username.clone(),
            display_name: session.username.clone(),
            avatar_url: session.avatar_url.clone(),
            nickname: existing.as_ref().and_then(|e| e.nickname.clone()),
            avatar_seed: existing.as_ref().and_then(|e| e.avatar_seed.clone()),
            settings: match existing.as_ref() {
                Some(existing) => match outcome.existing_patch {
                    Some(patch) => patch.clone().apply(existing.settings.clone()),
                    None => existing.settings.clone(),
                },
                None => outcome.new_account,
            },
            position: existing.as_ref().map(|e| e.position).unwrap_or(position),
            created_at: existing
                .as_ref()
                .map(|e| e.created_at)
                .unwrap_or_else(Timestamp::now),
            // ! Always the method that just produced this credential: an
            // account signed in again through another flow shows the source
            // of its current session, not the one it was first added with.
            source: outcome.source,
        };

        Ok((record, existing.is_some()))
    }
}
