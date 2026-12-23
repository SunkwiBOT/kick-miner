// ! Signing an account in, through the platform or a pasted token.

use base64::Engine;
use subtle::ConstantTimeEq;

use super::*;

// ! 24 random bytes, base64url: the one secret a Miner Connect session hands to
// the kick.com tab the dialog opens.
const KICK_LOGIN_NONCE_BYTES: usize = 24;

impl Manager {
    // ! « Add with Miner Connect »: opens a one-time session and returns its
    // nonce, from an authenticated call only, bound to the `entrance` that
    // call came through. Requires an unlocked vault the same way a
    // pasted-token check does. Pressed again, it replaces the session: the
    // previous nonce no longer lets anything in.
    pub async fn arm_kick_login(
        self: &Arc<Self>,
        entrance: KickLoginEntrance,
    ) -> Result<crate::api::ArmKickLoginResponse> {
        self.vault()?;

        let deadline =
            Timestamp::now() + SignedDuration::from_mins(crate::config::KICK_LOGIN_SESSION_MINUTES);
        let mut bytes = [0u8; KICK_LOGIN_NONCE_BYTES];

        rand::fill(&mut bytes);

        let nonce = Zeroizing::new(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes));

        {
            let mut state = locked(&self.kick_login);

            *state = Some(KickLoginArming {
                deadline,
                nonce: nonce.clone(),
                entrance,
                epoch: self.next_kick_login_epoch(),
                used: false,
            });
        }

        // ! A fresh session starts a fresh story: the dialog must not read a
        // previous session's success as this one's.
        *locked(&self.kick_login_completed) = None;
        self.changed.notify_waiters();

        Ok(crate::api::ArmKickLoginResponse {
            status: KickLoginStatus {
                armed: true,
                deadline: Some(deadline),
                completed_account_id: None,
                refreshed: false,
            },
            nonce: nonce.to_string(),
        })
    }

    // ! Closing the add-account dialog, a dashboard sign-out or the vault
    // locking call this; a closed session answers `Error::KickLoginNotArmed`.
    pub fn disarm_kick_login(&self) {
        {
            let mut state = locked(&self.kick_login);

            *state = None;
            self.next_kick_login_epoch();
        }

        self.changed.notify_waiters();
    }

    // ! Called with `kick_login` held, so the epoch and the session move together.
    fn next_kick_login_epoch(&self) -> u64 {
        self.kick_login_epoch
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            + 1
    }

    // ! A lapsed session clears itself here instead of waiting for the next
    // arm or send, so the snapshot never shows it open past its end. One whose
    // nonce already let a request in stays open until that request is done.
    pub fn kick_login_status(&self) -> KickLoginStatus {
        let mut state = locked(&self.kick_login);

        if state
            .as_ref()
            .is_some_and(|arming| !arming.used && arming.deadline <= Timestamp::now())
        {
            *state = None;
        }

        let completed = locked(&self.kick_login_completed).clone();
        let refreshed = completed
            .as_ref()
            .is_some_and(|signed_in| signed_in.refreshed);
        let completed_account_id = completed.map(|signed_in| signed_in.account_id);

        match state.as_ref() {
            Some(arming) => KickLoginStatus {
                armed: true,
                deadline: Some(arming.deadline),
                completed_account_id,
                refreshed,
            },
            None => KickLoginStatus {
                armed: false,
                deadline: None,
                completed_account_id,
                refreshed,
            },
        }
    }

    // ! Miner Connect (`KickLoginRoute::Submit`, both platforms) posts here
    // with no dashboard session of its own, so the session's nonce, through
    // the entrance it was opened at, is the only gate. A wrong, used or
    // lapsed nonce, one sent through another entrance, or no session at all,
    // gets the same `KickLoginNotArmed`, compared in constant time and before
    // any log line: nothing tells them apart, and only the right nonce at the
    // right entrance is spent, at once, before Kick is asked: whatever Kick
    // answers, the session is over.
    pub async fn finish_kick_login(
        self: &Arc<Self>,
        entrance: &KickLoginEntrance,
        nonce: &str,
        token: &str,
    ) -> Result<SignedIn> {
        let epoch = {
            let mut state = locked(&self.kick_login);
            let now = Timestamp::now();

            match state.as_mut() {
                Some(arming)
                    if !arming.used
                        && arming.deadline > now
                        && bool::from(arming.nonce.as_bytes().ct_eq(nonce.as_bytes()))
                        && arming.entrance == *entrance =>
                {
                    arming.used = true;
                    arming.epoch
                }
                _ => return Err(Error::KickLoginNotArmed),
            }
        };

        let outcome = self.land_kick_login(epoch, token).await;
        let mut state = locked(&self.kick_login);
        let current = state.as_ref().is_some_and(|arming| arming.epoch == epoch);

        if current {
            *state = None;
            self.next_kick_login_epoch();

            if let Ok(signed_in) = &outcome {
                *locked(&self.kick_login_completed) = Some(signed_in.clone());
            }
        }

        drop(state);
        self.changed.notify_waiters();

        outcome
    }

    // ! Only into the session the nonce opened, still open: one closed or
    // replaced while Kick answered never gets the account.
    async fn land_kick_login(self: &Arc<Self>, epoch: u64, token: &str) -> Result<SignedIn> {
        within_token_line_max(token)?;
        self.vault()?;

        let token = crate::kick::auth::parse_pasted_session(token)?;
        let http = self.http()?;
        let session = crate::kick::auth::submitted_session(&http, &token).await?;
        let user_id = session.user_id.to_string();

        self.check_kept_proxy(&user_id, false).await?;

        if !locked(&self.kick_login)
            .as_ref()
            .is_some_and(|arming| arming.epoch == epoch)
        {
            return Err(Error::KickLoginNotArmed);
        }

        self.finish_login(
            session,
            token,
            LoginOutcome {
                source: AccountSource::Extension,
                new_account: AccountSettings {
                    enabled: false,
                    ..AccountSettings::default()
                },
                existing_patch: None,
            },
            &CancellationToken::new(),
        )
        .await
        .and_then(|id| id.ok_or(Error::VaultLocked))
    }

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

        let (kind, message) = if refreshed {
            (EventKind::LoginRefreshed, "sign-in refreshed")
        } else {
            (EventKind::LoginCompleted, "signed in")
        };
        let event = MinerEvent::new(
            &id,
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

        Ok(Some(SignedIn {
            account_id: id,
            refreshed,
        }))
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
