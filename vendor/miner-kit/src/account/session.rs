use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use jiff::{SignedDuration, Timestamp};
use reqwest::{Method, Response, StatusCode};
use serde::{Deserialize, Serialize};
use tokio::sync::{watch, Mutex, OwnedMutexGuard};
use tokio_util::sync::CancellationToken;

use super::api::{read_json, status_error, Api};
use super::installation::{InstallationInfo, Profile};
use super::tokens::{AccessToken, TokenPair, TokenResponse, TokenStore};
use super::{Config, Error, Route, MINER_SCOPES, REFRESH_MARGIN};
use crate::Secret;

const DEVICE_CODE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(5);
const SLOW_DOWN_STEP: Duration = Duration::from_secs(5);

const ME_PATH: &str = "me";

#[derive(Deserialize)]
struct MeResponse {
    account: Profile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConnectionState {
    SignedOut,
    Connected,
    #[serde(rename_all = "camelCase")]
    Unreachable {
        since: Timestamp,
        last_catalogue_at: Option<Timestamp>,
        signed_in: bool,
    },
    Revoked,
}

impl ConnectionState {
    pub const fn signed_in(&self) -> bool {
        matches!(
            self,
            Self::Connected
                | Self::Unreachable {
                    signed_in: true,
                    ..
                }
        )
    }
}

#[derive(Debug, Clone)]
pub struct DeviceAuthorization {
    device_code: Secret,
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: Option<String>,
    pub expires_at: Timestamp,
    pub interval: Duration,
}

#[derive(Deserialize)]
struct DeviceAuthorizationResponse {
    device_code: Secret,
    user_code: String,
    verification_uri: String,
    verification_uri_complete: Option<String>,
    expires_in: u64,
    interval: Option<u64>,
}

#[derive(Clone)]
pub struct Session {
    inner: Arc<Inner>,
}

struct Inner {
    api: Api,
    store: Arc<dyn TokenStore>,
    tokens: Arc<Mutex<Option<TokenPair>>>,
    state: watch::Sender<ConnectionState>,
    last_catalogue_at: StdMutex<Option<Timestamp>>,
    // ! The pair in memory is newer than the stored one (its save failed):
    // saved again at the next use, since after a restart the stored refresh
    // token would be the one already spent.
    unsaved: AtomicBool,
}

impl Session {
    pub fn new(config: Config, store: Arc<dyn TokenStore>) -> Result<Self, Error> {
        let api = Api::new(config)?;
        let tokens = store.load().map_err(Error::TokenStore)?;
        let state = if tokens.is_some() {
            ConnectionState::Connected
        } else {
            ConnectionState::SignedOut
        };

        Ok(Self {
            inner: Arc::new(Inner {
                api,
                store,
                tokens: Arc::new(Mutex::new(tokens)),
                state: watch::Sender::new(state),
                last_catalogue_at: StdMutex::new(None),
                unsaved: AtomicBool::new(false),
            }),
        })
    }

    // ! Takes over from `Config::route` for every later request. The
    // tokens and the connection state are kept.
    pub fn set_route(&self, route: &Route) -> Result<(), Error> {
        self.inner.api.set_route(route)
    }

    pub fn state(&self) -> ConnectionState {
        self.inner.state.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<ConnectionState> {
        self.inner.state.subscribe()
    }

    pub fn set_last_catalogue_at(&self, at: Timestamp) {
        let mut last = self.last_catalogue_at();

        *last = Some(at);
        self.inner.state.send_if_modified(|state| match state {
            ConnectionState::Unreachable {
                last_catalogue_at, ..
            } => {
                *last_catalogue_at = Some(at);
                true
            }
            _ => false,
        });
    }

    pub fn mark_reachable(&self) {
        self.inner.state.send_if_modified(|state| {
            let ConnectionState::Unreachable { signed_in, .. } = *state else {
                return false;
            };

            *state = if signed_in {
                ConnectionState::Connected
            } else {
                ConnectionState::SignedOut
            };
            true
        });
    }

    // ! Signed out too: the public catalogue comes from the same API. A revoked
    // sign-in keeps its own banner, which asks to sign in again.
    pub fn mark_unreachable(&self) {
        let last = self.last_catalogue_at();

        self.inner.state.send_if_modified(|state| {
            let signed_in = match state {
                ConnectionState::Connected => true,
                ConnectionState::SignedOut => false,
                ConnectionState::Unreachable { .. } | ConnectionState::Revoked => return false,
            };

            *state = ConnectionState::Unreachable {
                since: Timestamp::now(),
                last_catalogue_at: *last,
                signed_in,
            };
            true
        });
    }

    pub async fn start_device_authorization(
        &self,
        info: &InstallationInfo,
    ) -> Result<DeviceAuthorization, Error> {
        let scope = MINER_SCOPES.join(" ");
        let form = [
            ("client_id", self.inner.api.client_id()),
            ("scope", scope.as_str()),
            ("installation_version", info.version.as_str()),
            ("installation_kind", info.kind.as_str()),
        ];
        let response = self
            .inner
            .api
            .oauth::<DeviceAuthorizationResponse>("oauth/device_authorization", &form)
            .await??;
        let lifetime = i64::try_from(response.expires_in)
            .map(SignedDuration::from_secs)
            .map_err(|_| Error::InvalidResponse("device code lifetime".into()))?;
        let expires_at = Timestamp::now()
            .checked_add(lifetime)
            .map_err(|_| Error::InvalidResponse("device code lifetime".into()))?;

        Ok(DeviceAuthorization {
            device_code: response.device_code,
            user_code: response.user_code,
            verification_uri: response.verification_uri,
            verification_uri_complete: response.verification_uri_complete,
            expires_at,
            interval: response
                .interval
                .map_or(DEFAULT_POLL_INTERVAL, Duration::from_secs),
        })
    }

    pub async fn complete_device_authorization(
        &self,
        authorization: &DeviceAuthorization,
        cancel: &CancellationToken,
    ) -> Result<(), Error> {
        let form = [
            ("grant_type", DEVICE_CODE_GRANT),
            ("device_code", authorization.device_code.expose()),
            ("client_id", self.inner.api.client_id()),
        ];
        let mut interval = authorization.interval;

        loop {
            let remaining = Timestamp::now().duration_until(authorization.expires_at);
            let Ok(remaining) = Duration::try_from(remaining) else {
                return Err(Error::DeviceCodeExpired);
            };

            if remaining.is_zero() {
                return Err(Error::DeviceCodeExpired);
            }

            tokio::select! {
                () = cancel.cancelled() => return Err(Error::Cancelled),
                () = tokio::time::sleep(interval.min(remaining)) => {}
            }

            if interval > remaining {
                return Err(Error::DeviceCodeExpired);
            }

            let reply = tokio::select! {
                () = cancel.cancelled() => return Err(Error::Cancelled),
                reply = self.inner.api.oauth::<TokenResponse>("oauth/token", &form) => reply,
            };

            match reply {
                Ok(Ok(response)) => return self.install(response).await,
                Ok(Err(refusal)) => match refusal.code.as_str() {
                    "authorization_pending" => {}
                    "slow_down" => interval += SLOW_DOWN_STEP,
                    "access_denied" => return Err(Error::AccessDenied),
                    "expired_token" => return Err(Error::DeviceCodeExpired),
                    _ => return Err(refusal.into()),
                },
                // ! RFC 8628 §3.5: back off exponentially while the server cannot be reached.
                Err(error) if error.is_unreachable() => {
                    interval = interval.saturating_mul(2).max(SLOW_DOWN_STEP);
                }
                Err(error) => return Err(error),
            }
        }
    }

    pub async fn access_token(&self) -> Result<AccessToken, Error> {
        let tokens = self.inner.tokens.clone().lock_owned().await;

        match tokens.as_ref() {
            None => Err(self.missing_tokens_error()),
            Some(pair) if pair.is_fresh(Timestamp::now(), REFRESH_MARGIN) => {
                if self.inner.unsaved.load(Ordering::Acquire) {
                    let _ = self.save(pair);
                }

                Ok(pair.access_token())
            }
            Some(_) => self.refresh(tokens).await,
        }
    }

    // ! Callers that got a 401 with `rejected` share one refresh: the first
    // one refreshes, the others find a different token already in place.
    pub async fn renew_rejected(&self, rejected: &AccessToken) -> Result<AccessToken, Error> {
        let tokens = self.inner.tokens.clone().lock_owned().await;

        match tokens.as_ref() {
            None => Err(self.missing_tokens_error()),
            Some(pair) if pair.access_token() != *rejected => Ok(pair.access_token()),
            Some(_) => self.refresh(tokens).await,
        }
    }

    pub async fn sign_out(&self) -> Result<(), Error> {
        let mut tokens = self.inner.tokens.lock().await;
        let pair = tokens.take();
        let cleared = self.inner.store.clear().map_err(Error::TokenStore);

        self.set_state(ConnectionState::SignedOut);
        drop(tokens);

        let revoked = match pair {
            Some(pair) => {
                let form = [
                    ("token", pair.refresh_token().expose()),
                    ("token_type_hint", "refresh_token"),
                    ("client_id", self.inner.api.client_id()),
                ];

                self.inner.api.oauth_empty("oauth/revoke", &form).await
            }
            None => Ok(()),
        };

        cleared?;
        revoked
    }

    pub async fn me(&self) -> Result<Profile, Error> {
        let response = self.send(Method::GET, ME_PATH, None).await?;

        read_json::<MeResponse>(response).await.map(|me| me.account)
    }

    pub(crate) async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Bytes>,
    ) -> Result<Response, Error> {
        self.send_keeping(method, path, body, None).await
    }

    // ! A `kept` refusal is answered as a response the caller reads itself,
    // never as an error.
    pub(crate) async fn send_keeping(
        &self,
        method: Method,
        path: &str,
        body: Option<Bytes>,
        kept: Option<StatusCode>,
    ) -> Result<Response, Error> {
        let token = self.access_token().await?;
        let response = self.track(
            self.inner
                .api
                .bearer(method.clone(), path, &token, body.clone())
                .await
                .and_then(|response| {
                    if Some(response.status()) == kept {
                        Ok(response)
                    } else {
                        successful_or_unauthorized(response)
                    }
                }),
        )?;

        if response.status() != StatusCode::UNAUTHORIZED {
            return Ok(response);
        }

        let token = self.renew_rejected(&token).await?;

        self.track(
            self.inner
                .api
                .bearer(method, path, &token, body)
                .await
                .and_then(|response| {
                    if Some(response.status()) == kept {
                        Ok(response)
                    } else {
                        successful(response)
                    }
                }),
        )
    }

    async fn refresh(
        &self,
        tokens: OwnedMutexGuard<Option<TokenPair>>,
    ) -> Result<AccessToken, Error> {
        let session = self.clone();

        // ! Detached from the caller: dropping a request mid-refresh would
        // lose the rotated pair and burn the single-use refresh token.
        let refresh = tokio::spawn(async move { session.refresh_locked(tokens).await });

        match refresh.await {
            Ok(result) => result,
            Err(error) => match error.try_into_panic() {
                Ok(panic) => std::panic::resume_unwind(panic),
                Err(_) => Err(Error::Cancelled),
            },
        }
    }

    async fn refresh_locked(
        &self,
        mut tokens: OwnedMutexGuard<Option<TokenPair>>,
    ) -> Result<AccessToken, Error> {
        let Some(pair) = tokens.as_ref() else {
            return Err(self.missing_tokens_error());
        };
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", pair.refresh_token().expose()),
            ("client_id", self.inner.api.client_id()),
        ];
        let reply = self.track(
            self.inner
                .api
                .oauth::<TokenResponse>("oauth/token", &form)
                .await,
        )?;

        match reply {
            Ok(response) => {
                let pair = response
                    .into_pair(Timestamp::now())
                    .map_err(Error::InvalidResponse)?;
                let token = pair.access_token();
                let _ = self.save(&pair);

                *tokens = Some(pair);
                self.set_state(ConnectionState::Connected);

                Ok(token)
            }
            Err(refusal) if refusal.code == "invalid_grant" => {
                *tokens = None;
                self.set_state(ConnectionState::Revoked);

                if let Err(error) = self.inner.store.clear() {
                    tracing::error!(%error, "could not clear the revoked account tokens");
                }

                Err(Error::Revoked)
            }
            Err(refusal) => Err(refusal.into()),
        }
    }

    async fn install(&self, response: TokenResponse) -> Result<(), Error> {
        let pair = response
            .into_pair(Timestamp::now())
            .map_err(Error::InvalidResponse)?;
        let mut tokens = self.inner.tokens.lock().await;
        let saved = self.save(&pair);

        *tokens = Some(pair);
        self.set_state(ConnectionState::Connected);

        saved
    }

    fn save(&self, pair: &TokenPair) -> Result<(), Error> {
        match self.inner.store.save(pair) {
            Ok(()) => {
                self.inner.unsaved.store(false, Ordering::Release);

                Ok(())
            }
            Err(error) => {
                tracing::error!(%error, "the account sign-in could not be saved: tried again at its next use");
                self.inner.unsaved.store(true, Ordering::Release);

                Err(Error::TokenStore(error))
            }
        }
    }

    fn track<T>(&self, result: Result<T, Error>) -> Result<T, Error> {
        match &result {
            Err(error) if error.is_unreachable() => self.mark_unreachable(),
            _ => self.mark_reachable(),
        }

        result
    }

    fn set_state(&self, next: ConnectionState) {
        self.inner.state.send_if_modified(|state| {
            if *state == next {
                return false;
            }

            *state = next;
            true
        });
    }

    fn missing_tokens_error(&self) -> Error {
        match *self.inner.state.borrow() {
            ConnectionState::Revoked => Error::Revoked,
            _ => Error::SignedOut,
        }
    }

    fn last_catalogue_at(&self) -> std::sync::MutexGuard<'_, Option<Timestamp>> {
        self.inner
            .last_catalogue_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn successful(response: Response) -> Result<Response, Error> {
    if response.status().is_success() {
        return Ok(response);
    }

    Err(status_error(&response))
}

fn successful_or_unauthorized(response: Response) -> Result<Response, Error> {
    if response.status() == StatusCode::UNAUTHORIZED {
        return Ok(response);
    }

    successful(response)
}
