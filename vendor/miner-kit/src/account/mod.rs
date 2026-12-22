mod api;
mod avatar;
mod error;
mod installation;
pub mod link;
pub mod miner_name;
mod session;
pub mod sheet;
pub mod site;
pub mod site_events;
pub mod stats;
pub mod status;
mod steam;
mod tokens;

use std::time::Duration;

use url::Url;

pub use crate::http::Route;

pub use error::Error;
pub use installation::{InstallationInfo, Profile};
pub use session::{ConnectionState, DeviceAuthorization, Session};
pub use steam::{SteamLink, SteamLinkGame, SteamLinks};
pub use tokens::{AccessToken, StoreError, TokenPair, TokenStore};

pub const MINER_SCOPES: &[&str] = &["profile:read", "stats:write"];

pub const ACCESS_TOKEN_PREFIX: &str = "dat_";
pub const REFRESH_TOKEN_PREFIX: &str = "drt_";

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

// ! How often the site gets its summary: the live status and the stats
// batch. The API reads an installation silent one interval plus 15 minutes
// as offline, and tells the same interval as its `refreshSeconds`.
pub const SYNC_INTERVAL: Duration = Duration::from_secs(15 * 60);

// ! Left on the access token when it is refreshed ahead of its expiry, so a
// request started just before never reaches the API with a dead token.
pub const REFRESH_MARGIN: Duration = Duration::from_secs(5 * 60);

// ! `base_url` is the product's API (`https://api.ttv-alerts.com`), `site_url`
// its site, where the account's picture lives.
#[derive(Debug, Clone)]
pub struct Config {
    pub base_url: Url,
    pub site_url: Url,
    pub client_id: String,
    pub user_agent: String,
    pub install_id: String,
    pub route: Route,
}

impl Config {
    pub fn new(
        base_url: Url,
        site_url: Url,
        client_id: impl Into<String>,
        user_agent: impl Into<String>,
        install_id: impl Into<String>,
    ) -> Self {
        Self {
            base_url,
            site_url,
            client_id: client_id.into(),
            user_agent: user_agent.into(),
            install_id: install_id.into(),
            route: Route::Direct,
        }
    }

    // ! Every request to the product API goes through it, never an app's
    // per-account platform proxy.
    pub fn with_route(mut self, route: Route) -> Self {
        self.route = route;
        self
    }
}
