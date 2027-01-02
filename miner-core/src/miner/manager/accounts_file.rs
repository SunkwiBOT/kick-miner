// ! Accounts moved with their sign-in, through a file (`miner_kit::accounts_file`).

use super::*;
use crate::api::{ExportAccountsRequest, ImportAccountsRequest};
use crate::kick::auth::{parse_pasted_session, submitted_session, Session};
use miner_kit::accounts_file::{self, Opening, SignIn, WriteError};
use serde::{Deserialize, Serialize};

// ! One kind of file, with the sign-ins or without.
pub(crate) const ACCOUNTS_FILE_KIND: &str = "kick-miner/account-settings";

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct MovedToken {
    session_token: String,
    // ! The slug of the account's own channel, which its name alone does not always give.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    channel: Option<String>,
}

pub(super) struct MovedAccount {
    sign_in: SignIn<MovedToken>,
    settings: AccountSettings,
}

impl Manager {
    // ! The app password again, before what an unlocked window alone must not do. Without one, who
    // sits at this computer may do anything already.
    pub async fn confirm_passphrase(&self, given: Option<&str>) -> Result<()> {
        if self.store.vault_mode()? == VaultMode::Passphrase {
            self.open_with_passphrase(given.unwrap_or_default()).await?;
        }

        Ok(())
    }

    // ! The caller has confirmed the password of whoever asks (`confirm_passphrase`,
    // `gate::confirm_password`).
    pub async fn export_accounts(&self, request: ExportAccountsRequest) -> Result<String> {
        let password = request
            .password
            .map(Zeroizing::new)
            .filter(|password| !password.is_empty());

        if password.as_ref().is_some_and(|password| {
            password.trim().chars().count() < accounts_file::PASSWORD_MIN_CHARS
        }) {
            return Err(Error::InvalidRequest("file password too short".to_owned()));
        }

        let mut sign_ins = Vec::with_capacity(request.account_ids.len());

        {
            let _vault_user = self.vault_user(None).await;
            let vault = self.vault()?;

            for id in &request.account_ids {
                sign_ins.push(self.moved_sign_in(id, &vault)?);
            }
        }

        let count = sign_ins.len();
        let protected = password.is_some();
        let accounts = request.accounts;
        let _one_at_a_time = self.deriving.lock().await;
        let content = blocking(move || {
            accounts_file::write(
                ACCOUNTS_FILE_KIND,
                &accounts,
                &sign_ins,
                password.as_ref().map(|password| password.as_str()),
            )
            .map_err(|error| match error {
                WriteError::TooLarge => Error::InvalidRequest(error.to_string()),
                WriteError::Json(_) | WriteError::Seal(_) => Error::Storage(error.to_string()),
            })
        })
        .await?;

        tracing::info!(
            accounts = count,
            protected,
            "accounts exported with their sign-in"
        );

        Ok(content)
    }

    // ! A proxy that cannot be read is never left out in silence: the account would reach Kick
    // from the other computer's own address.
    fn moved_sign_in(&self, id: &str, vault: &Vault) -> Result<SignIn<MovedToken>> {
        let unknown = || Error::UnknownAccount(id.to_owned());
        let (record, proxy_unreadable) = self.store.account_with_status(id)?.ok_or_else(unknown)?;

        if proxy_unreadable {
            return Err(Error::ProxyUnreadable);
        }

        let credential = self.store.load_credential(id, vault)?.ok_or_else(unknown)?;

        Ok(SignIn {
            id: record.id,
            login: record.login,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            nickname: record.nickname,
            avatar_seed: record.avatar_seed,
            proxy: record.settings.proxy,
            token: MovedToken {
                session_token: credential.token,
                channel: credential.identity.channel,
            },
        })
    }

    pub async fn open_accounts_file(
        &self,
        content: String,
        password: Option<String>,
    ) -> Result<Opening<AccountSettings>> {
        let contents = match self.read_accounts_file(content, password).await? {
            Ok(contents) => contents,
            Err(problem) => return Ok(Opening::Refused { problem }),
        };

        Ok(Opening::Opened {
            sign_ins: contents.sign_ins.iter().map(Into::into).collect(),
            accounts: contents.accounts,
            new_account: AccountSettings::default(),
        })
    }

    async fn read_accounts_file(
        &self,
        content: String,
        password: Option<String>,
    ) -> Result<std::result::Result<accounts_file::Contents<MovedToken>, accounts_file::Problem>>
    {
        let password = password.map(Zeroizing::new);
        let _one_at_a_time = self.deriving.lock().await;

        blocking(move || {
            Ok(accounts_file::read(
                ACCOUNTS_FILE_KIND,
                &content,
                password.as_ref().map(|password| password.as_str()),
            ))
        })
        .await
    }

    pub async fn import_accounts(
        self: &Arc<Self>,
        request: ImportAccountsRequest,
    ) -> Result<ImportTokensFlowView> {
        for chosen in &request.accounts {
            if let Some(settings) = &chosen.settings {
                settings.0.validate()?;
            }
        }

        let contents = self
            .read_accounts_file(request.content, request.password)
            .await?
            .map_err(|problem| Error::InvalidRequest(problem.to_string()))?;
        let mut found: HashMap<String, SignIn<MovedToken>> = contents
            .sign_ins
            .into_iter()
            .map(|sign_in| (sign_in.id.clone(), sign_in))
            .collect();
        let accounts = request
            .accounts
            .into_iter()
            .map(|chosen| {
                Ok(MovedAccount {
                    sign_in: found
                        .remove(&chosen.id)
                        .ok_or_else(|| Error::UnknownAccount(chosen.id.clone()))?,
                    settings: chosen
                        .settings
                        .map(|settings| settings.0)
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<Vec<_>>>()?;

        self.cancel_import_tokens().await;
        self.start_import(ImportLines::Moved(accounts)).await
    }

    // ! Checked like a pasted token, through the proxy the account will use. An account already here
    // keeps its settings and its proxy, and its sign-in too when the file's has ended; a new one is
    // then added all the same, waiting for a sign-in.
    pub(super) async fn import_moved(
        self: &Arc<Self>,
        MovedAccount { sign_in, settings }: MovedAccount,
        cancel: &CancellationToken,
    ) -> std::result::Result<ImportTokenOutcome, ImportLineError> {
        let here = self.store.account_with_status(&sign_in.id)?;
        let proxy = match &here {
            Some((_, true)) => return Err(Error::ProxyUnreadable.into()),
            Some((record, false)) => record.settings.proxy.clone(),
            None => crate::kick::http::trim_and_validate_proxy(&sign_in.proxy)?,
        };
        let http = proxied_http(
            self.effective_proxy(&proxy).await?.as_deref(),
            &self.requests,
        )?;
        let token = moved_token(&sign_in)?;
        let live = tokio::select! {
            () = cancel.cancelled() => return Err(ImportLineError::Cancelled),
            session = submitted_session(&http, &token) => match session {
                Ok(session) => Some(session),
                Err(Error::InvalidToken) => None,
                Err(error) => return Err(error.into()),
            },
        };
        let ended = live.is_none();

        if ended && here.is_some()
            || live
                .as_ref()
                .is_some_and(|session| session.user_id.to_string() != sign_in.id)
        {
            return Err(Error::InvalidToken.into());
        }

        let session = match live {
            Some(session) => session,
            None => as_written(&sign_in)?,
        };
        let outcome = LoginOutcome {
            source: AccountSource::ImportedToken,
            new_account: AccountSettings {
                enabled: false,
                proxy: proxy.clone(),
                ..AccountSettings::default()
            },
            existing_patch: None,
        };
        let saved = if ended {
            self.save_login(session, token, outcome, cancel)
                .await?
                .map(|(signed_in, _)| signed_in)
        } else {
            self.finish_login(session, token, outcome, cancel).await?
        };
        let signed_in = saved.ok_or(ImportLineError::Cancelled)?;

        if signed_in.refreshed {
            return Ok(signed_in.into());
        }

        let account_id = signed_in.account_id.clone();

        self.set_account_nickname(&account_id, sign_in.nickname.as_deref())?;
        self.set_account_avatar(&account_id, sign_in.avatar_seed.as_deref())?;
        // ! Paused until the user starts it: the computer it comes from may still farm with it. On
        // when its sign-in ended, or it would read as paused and never ask for one.
        self.set_account_settings(
            &account_id,
            AccountSettings {
                enabled: ended,
                proxy,
                ..settings
            },
        )
        .await?;

        Ok(if ended {
            ImportTokenOutcome::SignInAgain { account_id }
        } else {
            signed_in.into()
        })
    }
}

fn moved_token(sign_in: &SignIn<MovedToken>) -> Result<String> {
    within_token_line_max(&sign_in.token.session_token)?;

    parse_pasted_session(&sign_in.token.session_token)
}

// ! What only the file says: refused when it could name no Kick account.
fn as_written(sign_in: &SignIn<MovedToken>) -> Result<Session> {
    if crate::logins::normalize_login(&sign_in.login).is_none() {
        return Err(Error::InvalidToken);
    }

    Ok(Session {
        user_id: sign_in.id.parse().map_err(|_| Error::InvalidToken)?,
        username: sign_in.login.clone(),
        // ! Unchecked: the account's own first read gives it.
        avatar_url: None,
        channel: sign_in.token.channel.clone(),
    })
}
