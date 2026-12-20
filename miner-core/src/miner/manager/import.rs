// ! Importing many accounts' tokens at once.

use super::*;

impl Manager {
    // ! Runs as a cancellable background job, followed through the snapshot
    // like a login flow: a long list or a lock mid-import must not leave the
    // caller holding one open request with no way to know where it stopped.
    pub async fn start_import_tokens(
        self: &Arc<Self>,
        tokens: Vec<String>,
        settings: AccountSettingsPatch,
        apply_existing_settings: bool,
    ) -> Result<ImportTokensFlowView> {
        if tokens.len() > TOKENS_IMPORT_MAX {
            return Err(Error::InvalidRequest(format!(
                "{} tokens, at most {TOKENS_IMPORT_MAX}",
                tokens.len()
            )));
        }

        settings.validate()?;

        let mut settings = settings;

        settings.proxy = crate::kick::http::trim_and_validate_proxy(&settings.proxy)?;

        self.cancel_import_tokens().await;
        self.vault()?;

        let proxy = self.effective_proxy(&settings.proxy).await?;
        let http = Arc::new(proxied_http(proxy.as_deref(), &self.requests)?);
        let flow_id = miner_kit::ids::random_hex(8);
        let view = ImportTokensFlowView {
            flow_id: flow_id.clone(),
            lines: tokens.iter().map(|_| ImportTokenOutcome::Pending).collect(),
            status: ImportTokensFlowStatus::Running,
        };
        let cancel = CancellationToken::new();
        let (done_tx, done_rx) = watch::channel(false);
        // ! Registered under the vault hold: a lock either finds this job to
        // cancel and wait for, or comes first and the start is refused.
        let _vault_user = self.vault_user(None).await;

        self.vault()?;

        let raced = self.import.lock().await.replace(ImportFlow {
            view: view.clone(),
            cancel: cancel.clone(),
            done: done_rx,
        });

        if let Some(raced) = raced {
            raced.cancel.cancel();
        }

        let this = self.clone();
        let flow_id_for_task = flow_id.clone();

        tokio::spawn(async move {
            this.run_import(ImportJob {
                flow_id: flow_id_for_task,
                tokens,
                http,
                settings,
                apply_existing_settings,
                cancel,
            })
            .await;

            let _ = done_tx.send(true);
        });

        self.changed.notify_waiters();

        Ok(view)
    }

    // ! Each line keeps going after a failure: the other accounts in the
    // batch still import, and the caller sees exactly which line stopped
    // and why instead of a single error for the whole list. Cancellation
    // is checked between lines and around the one network call that
    // identifies a token, never mid-commit: once a line starts writing to
    // the store, it runs to completion rather than being dropped partway
    // between `upsert_account`, `stop_task`, `save_credential` and
    // `spawn_account`.
    pub(super) async fn run_import(self: Arc<Self>, job: ImportJob) {
        let ImportJob {
            flow_id,
            tokens,
            http,
            settings,
            apply_existing_settings,
            cancel,
        } = job;

        for (index, token) in tokens.into_iter().enumerate() {
            if cancel.is_cancelled() {
                break;
            }

            self.set_import_line(&flow_id, index, ImportTokenOutcome::Checking)
                .await;

            match self
                .import_one(&http, &token, &settings, apply_existing_settings, &cancel)
                .await
            {
                LineOutcome::Settled(outcome) => {
                    self.set_import_line(&flow_id, index, outcome).await;
                }
                LineOutcome::Cancelled => {
                    self.set_import_line(&flow_id, index, ImportTokenOutcome::Pending)
                        .await;
                    break;
                }
            }
        }

        let status = if cancel.is_cancelled() {
            ImportTokensFlowStatus::Cancelled
        } else {
            ImportTokensFlowStatus::Completed
        };

        self.set_import_status(&flow_id, status).await;
    }

    pub(super) async fn import_one(
        self: &Arc<Self>,
        http: &Arc<KickHttp>,
        token: &str,
        settings: &AccountSettingsPatch,
        apply_existing_settings: bool,
        cancel: &CancellationToken,
    ) -> LineOutcome {
        match self
            .import_one_inner(http, token, settings, apply_existing_settings, cancel)
            .await
        {
            Ok(SignedIn {
                account_id,
                refreshed,
            }) => LineOutcome::Settled(ImportTokenOutcome::Imported {
                account_id,
                refreshed,
            }),
            Err(ImportLineError::Cancelled) => LineOutcome::Cancelled,
            Err(ImportLineError::Failed(error)) => {
                tracing::warn!(%error, "a line in a token import failed");

                LineOutcome::Settled(ImportTokenOutcome::Failed {
                    problem: error.code(),
                })
            }
        }
    }

    pub(super) async fn import_one_inner(
        self: &Arc<Self>,
        default_http: &Arc<KickHttp>,
        token: &str,
        settings: &AccountSettingsPatch,
        apply_existing_settings: bool,
        cancel: &CancellationToken,
    ) -> std::result::Result<SignedIn, ImportLineError> {
        within_token_line_max(token)?;

        let token = crate::kick::auth::parse_pasted_session(token)?;

        let session = tokio::select! {
            _ = cancel.cancelled() => return Err(ImportLineError::Cancelled),
            result = crate::kick::auth::submitted_session(default_http, &token) => result?,
        };
        let user_id = session.user_id.to_string();

        self.check_kept_proxy(&user_id, apply_existing_settings)
            .await?;

        self.finish_login(
            session,
            token,
            LoginOutcome {
                source: AccountSource::ImportedToken,
                // ! Always starts paused, same as a fresh window-sign-in
                // account: the setup wizard the import flow runs once
                // results are in decides the real `enabled` state.
                new_account: AccountSettings {
                    enabled: false,
                    ..settings.clone().apply(AccountSettings::default())
                },
                existing_patch: apply_existing_settings.then_some(settings),
            },
            cancel,
        )
        .await
        .map_err(ImportLineError::from)?
        .ok_or(ImportLineError::Cancelled)
    }

    // ! An existing account kept as is restarts on its own stored proxy: one
    // that no longer parses refuses the line, never a start without it.
    pub(super) async fn check_kept_proxy(
        &self,
        user_id: &str,
        apply_existing_settings: bool,
    ) -> Result<()> {
        if apply_existing_settings {
            return Ok(());
        }

        let Some((existing, proxy_unreadable)) = self.store.account_with_status(user_id)? else {
            return Ok(());
        };

        if proxy_unreadable {
            return Err(Error::ProxyUnreadable);
        }

        self.effective_proxy(&existing.settings.proxy)
            .await?
            .as_deref()
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .map(crate::kick::http::parse_proxy)
            .transpose()?;

        Ok(())
    }

    pub(super) async fn set_import_line(
        &self,
        flow_id: &str,
        index: usize,
        outcome: ImportTokenOutcome,
    ) {
        let mut import = self.import.lock().await;

        if let Some(flow) = import.as_mut().filter(|flow| flow.view.flow_id == flow_id) {
            if let Some(line) = flow.view.lines.get_mut(index) {
                *line = outcome;
            }
        }

        drop(import);
        self.changed.notify_waiters();
    }

    pub(super) async fn set_import_status(&self, flow_id: &str, status: ImportTokensFlowStatus) {
        let mut import = self.import.lock().await;

        if let Some(flow) = import.as_mut().filter(|flow| flow.view.flow_id == flow_id) {
            flow.view.status = status;
        }

        drop(import);
        self.changed.notify_waiters();
    }

    pub async fn import_status(&self) -> Option<ImportTokensFlowView> {
        self.import
            .lock()
            .await
            .as_ref()
            .map(|flow| flow.view.clone())
    }

    // ! A running flow is cancelled in place, not removed: the result
    // screen still has imported/failed lines to show once the job settles
    // it to `Cancelled` (see `run_import`). A no-op on an already settled
    // or absent flow; `dismiss_import_tokens` is the only way to clear a
    // settled one, so a cancel landing just after completion cannot drop
    // outcomes the UI has not seen yet.
    pub async fn cancel_import_tokens(&self) {
        let done = {
            let mut import = self.import.lock().await;

            import.as_mut().and_then(|flow| {
                if flow.view.status == ImportTokensFlowStatus::Running {
                    flow.cancel.cancel();

                    Some(flow.done.clone())
                } else {
                    None
                }
            })
        };

        if let Some(mut done) = done {
            let _ = done.wait_for(|done| *done).await;
        }

        self.changed.notify_waiters();
    }

    // ! Clears the flow outright, running or settled: closing the dialog
    // on a finished result, or a caller that wants it gone unconditionally
    // (`lock()`), goes through this instead of `cancel_import_tokens`. A
    // running job is cancelled and waited for first: hiding it must not
    // leave it writing behind a lock or a key switch.
    pub async fn dismiss_import_tokens(&self) {
        self.cancel_import_tokens().await;
        *self.import.lock().await = None;

        self.changed.notify_waiters();
    }
}
