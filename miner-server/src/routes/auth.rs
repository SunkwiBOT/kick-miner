use miner_core::{i18n, APP_NAME};
use miner_kit::server::gate::{
    authorize, ClientAddress, Gate, RouteRule, TokenGrant, TokenRefusal, Verdict,
};

use miner_kit::server::password::ChoiceStore;

use super::*;

impl ChoiceStore for AppState {
    fn revoke_tokens(&self) -> Result<(), String> {
        let revoked = self
            .manager
            .revoke_every_local_api_token()
            .map_err(|error| error.to_string())?;

        tracing::warn!("a new dashboard password: {revoked} local API token(s) revoked");

        Ok(())
    }

    fn password_kept(&self) {
        // ! Noted again at the next start.
        if let Err(error) = self.manager.note_password_kept() {
            tracing::warn!(%error, "could not note that a dashboard password was chosen");
        }
    }
}

impl Gate for AppState {
    type Code = ErrorCode;

    const UNAUTHORIZED: ErrorCode = ErrorCode::Unauthorized;
    const WRONG_PASSWORD: ErrorCode = ErrorCode::WrongPassword;
    const TOO_MANY_ATTEMPTS: ErrorCode = ErrorCode::TooManyAttempts;
    const CROSS_SITE_REQUEST: ErrorCode = ErrorCode::CrossSiteRequest;
    const INVALID_REQUEST: ErrorCode = ErrorCode::InvalidRequest;
    const NOT_FOUND: ErrorCode = ErrorCode::NotFound;
    const VAULT_LOCKED: ErrorCode = ErrorCode::VaultLocked;
    const APP_ONLY: ErrorCode = ErrorCode::AppOnly;
    const PASSWORD_NOT_CHOSEN: ErrorCode = ErrorCode::PasswordNotChosen;
    const PASSWORD_ALREADY_CHOSEN: ErrorCode = ErrorCode::PasswordAlreadyChosen;
    const PASSWORD_TOO_WEAK: ErrorCode = ErrorCode::PasswordTooWeak;
    const NOT_SUPPORTED: ErrorCode = ErrorCode::NotSupported;
    const STORAGE_ERROR: ErrorCode = ErrorCode::StorageError;

    const AUTH_PATH: &'static str = ApiRoute::Auth.path();
    const CHOOSE_PASSWORD_PATH: &'static str = ApiRoute::ChoosePassword.path();

    fn status(code: ErrorCode) -> StatusCode {
        status_of(code)
    }

    fn access(&self) -> &Access {
        &self.access
    }

    fn sessions(&self) -> &Sessions {
        &self.sessions
    }

    fn attempts(&self) -> &SignInAttempts {
        &self.attempts
    }

    fn token_attempts(&self) -> &SignInAttempts {
        &self.token_attempts
    }

    fn cookie_name(&self) -> &str {
        &self.cookie_name
    }

    fn framed_elsewhere(&self) -> bool {
        !self.frame_ancestors.is_empty()
    }

    async fn idle_limit(&self) -> Option<Duration> {
        self.manager.global_settings().await.auto_lock.idle_limit()
    }

    async fn unlocked(&self) -> bool {
        self.manager.vault_status().await.unlocked
    }

    async fn local_api_enabled(&self) -> bool {
        self.manager.global_settings().await.local_api.enabled
    }

    fn authenticate_token(
        &self,
        given: &str,
        visitor: IpAddr,
        required: Option<Permission>,
    ) -> Result<TokenGrant, TokenRefusal<ErrorCode>> {
        match self
            .manager
            .authenticate_local_api_token(given, visitor, required)
        {
            Ok(token) => Ok(TokenGrant {
                id: token.id,
                permissions: token.permissions,
                expires_at: token.expires_at,
            }),
            Err(miner_core::Error::TokenRejected) => Err(TokenRefusal::Rejected),
            Err(error) => Err(TokenRefusal::Denied(error.code())),
        }
    }

    fn route_rule(&self, path: &str) -> Option<RouteRule> {
        ApiRoute::from_path(path).map(|route| RouteRule {
            callers: route_callers(route),
            while_locked: usable_while_locked(route),
        })
    }

    fn refusal_text(
        &self,
        accept_language: Option<&str>,
        code: ErrorCode,
    ) -> Option<(&'static str, String)> {
        let language = accept_language.map_or(i18n::FALLBACK, i18n::from_accept_language);

        Some((language, i18n::refusal_text(language, code)?))
    }

    fn app_name(&self) -> &str {
        APP_NAME
    }

    fn redact(&self, text: &str) -> String {
        miner_core::logs::redact(text).into_owned()
    }

    fn tokens_only(&self) -> bool {
        self.tokens_only
    }
}

// ! Strict lock, as in the desktop window: while the app password locks the
// vault, a client reads only the reduced snapshot
// (`Manager::visible_snapshot`) and may only unlock or lock again
// (`Command::allowed_while_locked`), even signed in through remote access.
pub(super) async fn unlocked(state: &AppState) -> Result<(), Failure> {
    if state.unlocked().await {
        Ok(())
    } else {
        Err(ErrorCode::VaultLocked.into())
    }
}

fn usable_while_locked(route: ApiRoute) -> bool {
    matches!(
        route,
        ApiRoute::Activity
            | ApiRoute::Snapshot
            | ApiRoute::Command
            | ApiRoute::Events
            | ApiRoute::LocalApiEvents
    )
}

pub(super) async fn auth_status(
    State(state): State<Shared>,
    Extension(client): Extension<ClientAddress>,
    headers: HeaderMap,
) -> Result<Json<AuthResponse>, Failure> {
    // ! Any valid credential: a read-only token may tell what it is allowed.
    let verdict = authorize(&*state, &headers, client, None).await;

    // ! A token while the local API is off: no route answers it, this one neither.
    if let Verdict::Denied(ErrorCode::NotFound) = verdict {
        return Err(ErrorCode::NotFound.into());
    }
    let header_value = state
        .access
        .trusted_header_value(&headers, client.header_trusted);

    Ok(Json(AuthResponse {
        auth: AuthStatus {
            authorized: matches!(verdict, Verdict::Allowed(..)),
            public: state.access.is_public(),
            via_header: header_value.is_some(),
            header_user: header_value.map(|value| {
                value
                    .chars()
                    .take(miner_kit::server::sessions::LOGGED_VALUE_MAX_CHARS)
                    .collect()
            }),
            header_name: header_value
                .and(state.access.auth_header_name())
                .map(str::to_owned),
            ingress_trust: state.access.ingress_trust(),
            permissions: match &verdict {
                Verdict::Allowed(_, granted) => granted
                    .iter()
                    .map(LocalApiPermission::from_permission)
                    .collect(),
                Verdict::Refused | Verdict::Denied(_) | Verdict::LockedOut(_) => Vec::new(),
            },
            password: state.access.password().status(),
        },
    }))
}
