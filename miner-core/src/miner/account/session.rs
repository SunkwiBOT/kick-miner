use super::*;

impl<T: KickApi> AccountMiner<T> {
    // ! Kick, a proxy or Cloudflare can refuse a request while the session is
    // still good: only the probe endpoint decides that a sign-in is needed.
    pub(super) async fn session_refused(&mut self) {
        if self.status == AccountStatus::LoginRequired {
            return;
        }

        let checked_lately = self
            .session_valid_at
            .is_some_and(|at| at.elapsed() < REFUSAL_RECHECK_GAP);

        let checked = if checked_lately {
            Ok(())
        } else {
            self.validate_session().await
        };

        if let Err(Error::Unauthorized) = checked {
            self.require_login().await;
        }
    }

    pub(super) async fn require_login(&mut self) {
        self.forget_failures();
        self.set_status(
            AccountStatus::LoginRequired,
            Some(ErrorCode::SessionExpired),
        );
        self.login_checked_at = Some(tokio::time::Instant::now());
        self.login_probes = 0;

        let event = self
            .emit(
                EventKind::SessionExpired,
                "Kick session expired, sign in again",
            )
            .site(SiteEventDetail::ActionNeeded {
                action: ActionEvent {
                    reason: ActionReason::SessionExpired,
                    campaign_id: None,
                    campaign_name: None,
                    drop_name: None,
                    url: None,
                },
            });

        self.publish(event);
        self.stop_all_slots(StopReason::SignInRequired).await;
        self.close_sockets().await;
    }

    // ! The probe is what brings an account back after a false refusal; a
    // session that stays refused is asked less and less often.
    pub(super) async fn session_back(&mut self) -> bool {
        let gap = REFUSAL_RECHECK_GAP
            .saturating_mul(1 << self.login_probes.min(4))
            .min(SESSION_PROBE_INTERVAL);
        let checked_lately = self.login_checked_at.is_some_and(|at| at.elapsed() < gap);

        if checked_lately {
            return false;
        }

        self.login_checked_at = Some(tokio::time::Instant::now());
        self.login_probes = self.login_probes.saturating_add(1);

        if self.validate_session().await.is_err() {
            return false;
        }

        self.set_status(AccountStatus::Starting, None);

        let event = self
            .emit(EventKind::Info, "Kick session valid again")
            .context(EventContext {
                notice: Some(Notice::SessionValidAgain),
                ..EventContext::default()
            });

        self.publish(event);

        true
    }

    // ! A profile due is read with the probe, sooner than the session alone would be.
    pub(super) async fn ensure_session(&mut self) -> Result<()> {
        let valid_lately = self
            .session_valid_at
            .is_some_and(|at| at.elapsed() < SESSION_PROBE_INTERVAL);

        if valid_lately && !self.profile_due() {
            return Ok(());
        }

        self.validate_session().await
    }

    // ! Kick's data address gave no answer: whether its sign-in gives one tells a blocked address
    // from a connection that is down (`data_blocked`), and nothing else reads this one.
    pub(super) async fn ask_sign_in_host(&self, error: &Error) {
        if error.code() == ErrorCode::NetworkError {
            let _ = self.client.probe().await;
        }
    }

    pub(super) async fn validate_session(&mut self) -> Result<()> {
        let session = self.client.probe().await?;
        let now = tokio::time::Instant::now();

        self.session_valid_at = Some(now);
        self.own_channel = session.own_channel();

        // ! A rename is followed at the next probe, not a day later.
        let renamed = session.username != self.login;

        if self.profile_due() || renamed {
            self.profile_at = Some(now);
            self.apply_profile(session).await;
        }

        Ok(())
    }

    // ! Kick tells nobody when a user renames themselves or changes their picture: the probe
    // carries both, taken at start, at each « Refresh the account now », once a day and at once
    // when the probe names another user name.
    fn profile_due(&self) -> bool {
        self.profile_at
            .is_none_or(|at| at.elapsed() >= PROFILE_INTERVAL)
    }

    async fn apply_profile(&mut self, session: crate::kick::auth::Session) {
        let avatar_url = session.avatar_url;

        if session.username == self.login
            && session.username == self.display_name
            && avatar_url == self.avatar_url
        {
            return;
        }

        if let Err(error) = self.context.store.save_account_profile(
            &self.id,
            &session.username,
            &session.username,
            avatar_url.as_deref(),
        ) {
            tracing::warn!(account = %self.login, %error, "the account's new Kick profile was not saved");

            return;
        }

        tracing::info!(account = %self.login, login = %session.username, "the account's Kick profile changed");

        // ! Chat tells mentions apart by the account's own name.
        if session.username != self.login {
            self.client.set_username(&session.username);
            self.close_sockets().await;
            self.context
                .logs
                .rename_account(&self.login, &session.username);
        }

        self.login.clone_from(&session.username);
        self.display_name = session.username;
        self.avatar_url = avatar_url;
    }
}
