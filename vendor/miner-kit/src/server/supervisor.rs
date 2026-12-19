// ! Supervisor discovery (`contributors.home-assistant.io/apps/guides/services-discovery/`):
// an app with a `discovery:` entry in its `config.yaml` tells the Supervisor it is here, and
// Home Assistant offers the matching integration as "discovered". Confirmed against the current
// Supervisor API reference (`contributors.home-assistant.io/apps/supervisor-api/services/#discovery`):
// `POST /discovery` and `DELETE /discovery/<uuid>` need no `hassio_api`, only the `discovery:`
// entry and the app's own access to the Supervisor API (`SupervisorAccess`).

use std::error::Error as StdError;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::settings_key::SettingsKey;

// ! Not translated: shown in App settings › Security & proxy › Local API like
// any other token, so the user can read it, or revoke it there, at any time.
pub const DISCOVERY_TOKEN_NAME: &str = "Home Assistant (discovery)";
const DEFAULT_BASE_URL: &str = "http://supervisor";
// ! The Supervisor API is on the app's own internal network, always
// fast: a stuck request must not hang the discovery task forever.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const STATE_FILE: &str = "supervisor-discovery.json";
// ! Bound into the ciphertext (`SettingsKey::seal`): the sealed secret in
// `supervisor-discovery.json` does not open as any other field's value.
const DISCOVERY_TOKEN_FIELD: &str = "supervisor_discovery_token";

#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    #[error("local API token: {0}")]
    Tokens(Box<dyn StdError + Send + Sync>),
    #[error("discovery state file: {0}")]
    State(#[from] std::io::Error),
    #[error("Supervisor: {0}")]
    Supervisor(#[from] reqwest::Error),
}

pub struct MintedToken {
    pub id: String,
    pub secret: String,
}

// ! The app's local API tokens, as discovery needs them.
pub trait DiscoveryTokens {
    type Error: StdError + Send + Sync + 'static;

    fn settings_key(&self) -> &SettingsKey;
    // ! Whether `secret` still authenticates as the token `id`.
    fn token_matches(&self, id: &str, secret: &str) -> Result<bool, Self::Error>;
    fn mint_read_only(&self, name: &str) -> Result<MintedToken, Self::Error>;
    // ! Nothing to do for a token the user already revoked.
    fn revoke_if_present(&self, id: &str) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct DiscoveryState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    uuid: Option<String>,
    // ! The minted token this discovery message still announces, and its
    // secret sealed with the settings key: kept across restarts so an
    // app restart, update or host reboot never signs the integration
    // out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    token_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sealed_secret: Option<String>,
}

#[derive(Serialize)]
struct DiscoveryConfig<'a> {
    host: &'a str,
    port: u16,
    token: &'a str,
}

#[derive(Serialize)]
struct DiscoveryRequest<'a> {
    service: &'a str,
    config: DiscoveryConfig<'a>,
}

#[derive(Deserialize)]
struct Envelope {
    data: EnvelopeData,
}

#[derive(Deserialize)]
struct EnvelopeData {
    uuid: String,
}

// ! How the app reaches the Supervisor API. The Supervisor mounts a Unix socket of the app's own
// (`SUPERVISOR_SOCKET`): the socket itself names the app, no token is sent, and the Supervisor
// flags an app that still calls it over TCP as deprecated. An app whose `config.yaml` sets
// `supervisor_api_tcp: false` gets no `SUPERVISOR_TOKEN` at all, while an older Supervisor
// sets no socket and keeps the token: the socket wins whenever it is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupervisorAccess {
    #[cfg(unix)]
    Socket(PathBuf),
    Token(String),
}

impl SupervisorAccess {
    pub fn choose(socket: Option<PathBuf>, token: Option<String>) -> Option<Self> {
        #[cfg(unix)]
        if let Some(path) = socket {
            return Some(Self::Socket(path));
        }
        #[cfg(not(unix))]
        let _ = socket;

        token.map(Self::Token)
    }
}

pub struct SupervisorDiscovery {
    client: reqwest::Client,
    base_url: String,
    supervisor_token: Option<String>,
    service: &'static str,
    state_path: PathBuf,
}

fn tokens_error<E: StdError + Send + Sync + 'static>(error: E) -> DiscoveryError {
    DiscoveryError::Tokens(Box::new(error))
}

impl SupervisorDiscovery {
    // ! `service` is the integration's domain, the one its `manifest.json` lists.
    pub fn new(data_dir: &Path, access: SupervisorAccess, service: &'static str) -> Self {
        match access {
            #[cfg(unix)]
            SupervisorAccess::Socket(path) => Self::over_socket(data_dir, path, service),
            SupervisorAccess::Token(token) => {
                Self::with_base_url(data_dir, token, service, DEFAULT_BASE_URL.to_owned())
            }
        }
    }

    pub fn with_base_url(
        data_dir: &Path,
        supervisor_token: String,
        service: &'static str,
        base_url: String,
    ) -> Self {
        Self {
            // ! It carries `SUPERVISOR_TOKEN`: never through a proxy of the environment.
            client: reqwest::Client::builder()
                .timeout(REQUEST_TIMEOUT)
                .no_proxy()
                .build()
                .expect("a valid default Supervisor client"),
            base_url,
            supervisor_token: Some(supervisor_token),
            service,
            state_path: data_dir.join(STATE_FILE),
        }
    }

    // ! Over the socket the host name is never resolved: `DEFAULT_BASE_URL` only fills the
    // request's `Host` header.
    #[cfg(unix)]
    pub fn over_socket(data_dir: &Path, socket: PathBuf, service: &'static str) -> Self {
        Self {
            client: reqwest::Client::builder()
                .unix_socket(socket)
                .timeout(REQUEST_TIMEOUT)
                .build()
                .expect("a valid Supervisor socket client"),
            base_url: DEFAULT_BASE_URL.to_owned(),
            supervisor_token: None,
            service,
            state_path: data_dir.join(STATE_FILE),
        }
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.supervisor_token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    fn load_state(&self) -> DiscoveryState {
        std::fs::read_to_string(&self.state_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save_state(&self, state: &DiscoveryState) -> Result<(), DiscoveryError> {
        let text = serde_json::to_string(state).map_err(std::io::Error::from)?;

        crate::fs::replace_private(&self.state_path, text.as_bytes())?;

        Ok(())
    }

    // ! Called once at start, never on every snapshot: the Supervisor's
    // `/discovery` entry is a one-time "I am here", not a live status feed.
    // Idempotent across restarts: the discovery token is kept while it
    // still authenticates, and the previous discovery message (found by the
    // uuid saved last time) is replaced, never piled up.
    pub async fn announce<T: DiscoveryTokens>(
        &self,
        tokens: &T,
        host: &str,
        port: u16,
    ) -> Result<(), DiscoveryError> {
        let mut state = self.load_state();
        let secret = self.discovery_secret(tokens, &mut state)?;

        if let Some(uuid) = state.uuid.take() {
            // ! Best effort: a message the Supervisor already dropped (app
            // reinstalled, Supervisor restarted) answers 404, not worth
            // failing the new announcement over.
            let _ = self.delete_discovery(&uuid).await;
        }

        state.uuid = Some(self.post_discovery(host, port, &secret).await?);

        self.save_state(&state)
    }

    // ! The secret this message announces: the saved token while its sealed
    // secret still opens and still authenticates as that exact token (the
    // user may have revoked it by hand), else a freshly minted one. Only the
    // token this app minted, found by its id, is ever revoked: a user's own
    // token under the same name is never touched.
    fn discovery_secret<T: DiscoveryTokens>(
        &self,
        tokens: &T,
        state: &mut DiscoveryState,
    ) -> Result<String, DiscoveryError> {
        if let (Some(id), Some(sealed)) = (&state.token_id, &state.sealed_secret) {
            if let Ok(secret) = tokens.settings_key().open(DISCOVERY_TOKEN_FIELD, sealed) {
                if tokens.token_matches(id, &secret).map_err(tokens_error)? {
                    return Ok(secret);
                }
            }

            tokens.revoke_if_present(id).map_err(tokens_error)?;
        }

        let minted = tokens
            .mint_read_only(DISCOVERY_TOKEN_NAME)
            .map_err(tokens_error)?;

        state.token_id = Some(minted.id);
        state.sealed_secret = Some(
            tokens
                .settings_key()
                .seal(DISCOVERY_TOKEN_FIELD, &minted.secret),
        );

        // ! Saved before the announcement: a Supervisor that refuses or is
        // unreachable never makes the next start mint yet another token.
        self.save_state(state)?;

        Ok(minted.secret)
    }

    async fn post_discovery(
        &self,
        host: &str,
        port: u16,
        token: &str,
    ) -> Result<String, DiscoveryError> {
        let envelope: Envelope = self
            .authorized(self.client.post(format!("{}/discovery", self.base_url)))
            .json(&DiscoveryRequest {
                service: self.service,
                config: DiscoveryConfig { host, port, token },
            })
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(envelope.data.uuid)
    }

    async fn delete_discovery(&self, uuid: &str) -> Result<(), DiscoveryError> {
        self.authorized(
            self.client
                .delete(format!("{}/discovery/{uuid}", self.base_url)),
        )
        .send()
        .await?
        .error_for_status()?;

        Ok(())
    }
}
