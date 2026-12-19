// ! The Steam accounts the user linked on the product site for their games
// (« Link another Steam account » on its account page): each one's SteamID64,
// profile and owned games, read by the site with its own Steam Web API key and
// cached there 6 hours. Every product API answers the same contract.

use bytes::Bytes;
use jiff::Timestamp;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use url::Url;

use super::api::read_json;
use super::{Config, Error, Session};

const STEAM_LINKS_PATH: &str = "me/steam/links";
const STEAM_LINK_REFRESH_PATH: &str = "me/steam/links/refresh";
// ! On the site, where the user signs in through Steam to link one more
// account for its games, never as a sign-in method.
const STEAM_CONNECT_PATH: &str = "account/steam/connect";
const STEAM_CONNECT_INTENT: (&str, &str) = ("intent", "library");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLinks {
    pub links: Vec<SteamLink>,
    // ! How often the site reads one Steam account again by hand at most.
    pub refresh_floor_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLink {
    pub steam_id: String,
    pub persona_name: Option<String>,
    pub avatar_url: Option<String>,
    // ! False when the profile's game details are private: `games` is then empty.
    pub games_visible: bool,
    #[serde(default)]
    pub games: Vec<SteamLinkGame>,
    // ! `None` until Steam first answered the site for this account.
    pub refreshed_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLinkGame {
    pub app_id: u32,
    pub name: String,
    #[serde(default)]
    pub playtime_minutes: u64,
    pub icon_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SteamLinkTarget<'a> {
    steam_id: &'a str,
}

fn target(steam_id: &str) -> Bytes {
    Bytes::from(
        serde_json::to_vec(&SteamLinkTarget { steam_id }).expect("a SteamID64 always serializes"),
    )
}

impl Session {
    pub async fn steam_links(&self) -> Result<SteamLinks, Error> {
        read_json(self.send(Method::GET, STEAM_LINKS_PATH, None).await?).await
    }

    // ! The site reads that Steam account again at most once every
    // `refresh_floor_minutes`: sooner, it answers `Error::RateLimited` and
    // `steam_links` still gives the last read. A Steam account no longer
    // linked is `Error::Status { status: 404 }`.
    pub async fn refresh_steam_link(&self, steam_id: &str) -> Result<SteamLink, Error> {
        read_json(
            self.send(
                Method::POST,
                STEAM_LINK_REFRESH_PATH,
                Some(target(steam_id)),
            )
            .await?,
        )
        .await
    }

    // ! Also succeeds when the site no longer links it.
    pub async fn unlink_steam_link(&self, steam_id: &str) -> Result<(), Error> {
        self.send(Method::DELETE, STEAM_LINKS_PATH, Some(target(steam_id)))
            .await
            .map(drop)
    }
}

impl Config {
    // ! Opened in the user's browser: the site's own session, never the app's token.
    pub fn steam_connect_url(&self) -> Url {
        let mut url = self.site_url.clone();

        if let Ok(mut segments) = url.path_segments_mut() {
            segments
                .pop_if_empty()
                .extend(STEAM_CONNECT_PATH.split('/'));
        }

        url.query_pairs_mut()
            .append_pair(STEAM_CONNECT_INTENT.0, STEAM_CONNECT_INTENT.1);

        url
    }
}
