use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use miner_kit::sync::locked;
use reqwest::Method;

use super::http::KickHttp;
use super::types::{parse_category, text, unwrap_data, Category};
use super::{KICK_ORIGIN, WEB_ORIGIN};
use crate::error::{Error, Result};
use crate::requests::RequestKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Livestream {
    // ! The numeric id this endpoint returns, used for the viewer socket's
    // `tracking.user.watch.livestream` payload: `category_livestreams` below
    // answers a *different* id space (a string ULID) for the same stream.
    pub id: u64,
    pub category: Option<Category>,
    pub viewers: u32,
    pub is_live: bool,
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    pub id: u64,
    pub chatroom_id: u64,
    pub user_id: u64,
    pub slug: String,
    pub username: String,
    pub avatar_url: Option<String>,
    pub livestream: Option<Livestream>,
}

// ! How long one channel read answers every account sending through the same address: the
// public part read here is the same for each of them.
pub const SHARED_READ_FOR: Duration = Duration::from_secs(45);

type SharedRead = Arc<tokio::sync::Mutex<Option<(tokio::time::Instant, Channel)>>>;

// ! One read-through cache per egress, like its rate limiter: accounts listing the same channel
// read it once per `SHARED_READ_FOR`, the others waiting for that read instead of sending
// their own. A failure is never shared: the next account asks for itself.
#[derive(Default)]
pub struct ChannelReads(Mutex<HashMap<String, SharedRead>>);

static CHANNEL_READS: LazyLock<Mutex<HashMap<Option<String>, Arc<ChannelReads>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

impl ChannelReads {
    pub fn for_egress(proxy: Option<&str>) -> Arc<Self> {
        locked(&CHANNEL_READS)
            .entry(proxy.map(str::to_owned))
            .or_default()
            .clone()
    }

    pub async fn read(
        &self,
        slug: &str,
        fetch: impl Future<Output = Result<Channel>>,
    ) -> Result<Channel> {
        let entry = {
            let mut entries = locked(&self.0);

            entries.retain(|_, entry| {
                entry.try_lock().map_or(true, |read| {
                    read.as_ref()
                        .is_some_and(|(at, _)| at.elapsed() < SHARED_READ_FOR)
                })
            });

            entries.entry(slug.to_owned()).or_default().clone()
        };
        let mut read = entry.lock().await;

        if let Some((_, channel)) = read
            .as_ref()
            .filter(|(at, _)| at.elapsed() < SHARED_READ_FOR)
        {
            return Ok(channel.clone());
        }

        let channel = fetch.await?;

        *read = Some((tokio::time::Instant::now(), channel.clone()));

        Ok(channel)
    }
}

// ! Auth is optional here: a guest call answers
// the same shape as an authenticated one, minus anything account-specific.
pub async fn channel(
    http: &KickHttp,
    token: Option<&str>,
    slug: &str,
    account_id: Option<&str>,
) -> Result<Channel> {
    let address = format!("{KICK_ORIGIN}/api/v2/channels/{slug}");
    let body = http
        .send(
            Method::GET,
            &address,
            token,
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await?;

    parse_channel(&body)
}

fn parse_channel(body: &serde_json::Value) -> Result<Channel> {
    let id = body["id"]
        .as_u64()
        .ok_or_else(|| Error::InvalidResponse("channel id missing".into()))?;
    let chatroom_id = body["chatroom"]["id"].as_u64().unwrap_or(id);
    let user_id = body["user_id"].as_u64().unwrap_or(id);
    let slug =
        text(&body["slug"]).ok_or_else(|| Error::InvalidResponse("channel slug missing".into()))?;
    let username = text(&body["user"]["username"]).unwrap_or_else(|| slug.clone());
    let avatar_url = text(&body["user"]["profile_pic"]);
    let livestream = body["livestream"]
        .is_object()
        .then(|| parse_livestream(&body["livestream"]));

    Ok(Channel {
        id,
        chatroom_id,
        user_id,
        slug,
        username,
        avatar_url,
        livestream,
    })
}

fn parse_livestream(value: &serde_json::Value) -> Livestream {
    let category = value["categories"]
        .as_array()
        .and_then(|list| list.first())
        .and_then(parse_category);

    Livestream {
        id: value["id"].as_u64().unwrap_or_default(),
        category,
        viewers: value["viewer_count"].as_u64().map_or(0, |v| v as u32),
        is_live: value["is_live"].as_bool().unwrap_or(true),
        title: text(&value["session_title"]),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveChannel {
    pub channel_id: u64,
    pub slug: String,
    pub username: String,
    pub viewers: u32,
    pub category: Option<Category>,
    pub title: Option<String>,
}

// ! `category_id` is the subcategory id (e.g. a specific game), the same
// space `DropCampaign::category` reads from, not the broad parent category;
// `None` lists the site's top live channels unfiltered instead.
pub async fn category_livestreams(
    http: &KickHttp,
    token: Option<&str>,
    category_id: Option<&str>,
    limit: u32,
    account_id: Option<&str>,
) -> Result<Vec<LiveChannel>> {
    let mut address =
        format!("{WEB_ORIGIN}/api/v1/livestreams?limit={limit}&sort=viewer_count_desc");
    if let Some(category_id) = category_id {
        address.push_str(&format!("&category_id={category_id}"));
    }
    let body = http
        .send(
            Method::GET,
            &address,
            token,
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await?;
    let list = unwrap_data(&body)["livestreams"]
        .as_array()
        .cloned()
        .unwrap_or_default();

    Ok(list.iter().filter_map(parse_live_channel).collect())
}

fn parse_live_channel(value: &serde_json::Value) -> Option<LiveChannel> {
    Some(LiveChannel {
        channel_id: value["channel"]["id"].as_u64()?,
        slug: text(&value["channel"]["slug"])?,
        username: text(&value["channel"]["username"]).unwrap_or_default(),
        viewers: value["viewer_count"].as_u64().map_or(0, |v| v as u32),
        category: parse_category(&value["category"]),
        title: text(&value["title"]),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowedChannel {
    // ! Kick's id of the channel, none where the page does not name it.
    pub id: Option<String>,
    pub slug: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    // ! None where the page does not tell.
    pub live: Option<bool>,
}

// ! `complete`: every page was read, every channel on them understood, and the caller's limit not
// reached. Only then does a channel missing from the list mean it is no longer followed.
#[derive(Debug, Clone, Default)]
pub struct FollowsRead {
    pub channels: Vec<FollowedChannel>,
    pub complete: bool,
}

#[derive(Debug, Clone)]
pub struct FollowsPage {
    pub channels: Vec<FollowedChannel>,
    pub next: Option<String>,
    pub complete: bool,
}

// ! A followed channel carries its fields at the top level or in its `channel`/`user`
// sub-objects: both are read.
pub async fn followed_page(
    http: &KickHttp,
    token: &str,
    cursor: Option<&str>,
    account_id: Option<&str>,
) -> Result<FollowsPage> {
    let mut address = format!("{KICK_ORIGIN}/api/v2/channels/followed-page");
    if let Some(cursor) = cursor {
        let encoded: String = url::form_urlencoded::byte_serialize(cursor.as_bytes()).collect();

        address.push_str(&format!("?cursor={encoded}"));
    }
    let body = http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await?;

    Ok(parse_followed_page(&body))
}

pub(crate) fn parse_followed_page(body: &serde_json::Value) -> FollowsPage {
    let listed = body["channels"].as_array();
    let channels: Vec<FollowedChannel> = listed
        .into_iter()
        .flatten()
        .filter_map(parse_followed_channel)
        .collect();

    FollowsPage {
        complete: listed.is_some_and(|listed| listed.len() == channels.len()),
        channels,
        next: text(&body["nextCursor"])
            .or_else(|| body["nextCursor"].as_u64().map(|cursor| cursor.to_string())),
    }
}

fn parse_followed_channel(value: &serde_json::Value) -> Option<FollowedChannel> {
    let slug = text(&value["channel_slug"])
        .or_else(|| text(&value["slug"]))
        .or_else(|| text(&value["channel"]["slug"]))
        .or_else(|| text(&value["user_username"]))
        .or_else(|| text(&value["username"]))?;
    let display_name = text(&value["user_username"])
        .or_else(|| text(&value["username"]))
        .or_else(|| text(&value["channel_name"]))
        .or_else(|| text(&value["name"]))
        .or_else(|| text(&value["channel"]["name"]))
        .unwrap_or_default();
    let avatar_url = avatar_from(value);

    let id = [&value["channel_id"], &value["channel"]["id"]]
        .into_iter()
        .find_map(|id| text(id).or_else(|| id.as_u64().map(|id| id.to_string())));

    Some(FollowedChannel {
        id,
        slug,
        display_name,
        avatar_url,
        live: value["is_live"].as_bool(),
    })
}

pub(super) fn avatar_from(value: &serde_json::Value) -> Option<String> {
    for scope in [value, &value["channel"], &value["user"]] {
        for key in ["profile_picture", "profile_pic", "profilepic", "profilePic"] {
            if let Some(avatar) = text(&scope[key]) {
                return Some(avatar);
            }
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub slug: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub live: bool,
}

// ! `channels[]`/`livestreams[]` and `categories[]` are independent arrays
// on the same response; either can be absent without the call being an error.
pub async fn search(
    http: &KickHttp,
    token: Option<&str>,
    query: &str,
    account_id: Option<&str>,
) -> Result<(Vec<Category>, Vec<SearchResult>)> {
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let address = format!("{KICK_ORIGIN}/api/search?searched_word={encoded}");
    let body = http
        .send(
            Method::GET,
            &address,
            token,
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await?;

    let channel_entries = body["channels"]
        .as_array()
        .filter(|list| !list.is_empty())
        .or_else(|| {
            body["livestreams"]
                .as_array()
                .filter(|list| !list.is_empty())
        });
    let channels = channel_entries
        .into_iter()
        .flatten()
        .filter_map(parse_search_result)
        .collect();
    let categories = body["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(parse_category)
        .collect();

    Ok((categories, channels))
}

fn parse_search_result(value: &serde_json::Value) -> Option<SearchResult> {
    let slug = text(&value["channel_slug"])
        .or_else(|| text(&value["slug"]))
        .or_else(|| text(&value["channel"]["slug"]))
        .or_else(|| text(&value["user_username"]))
        .or_else(|| text(&value["username"]))?;
    let display_name = text(&value["user_username"])
        .or_else(|| text(&value["username"]))
        .or_else(|| text(&value["channel_name"]))
        .or_else(|| text(&value["name"]))
        .or_else(|| text(&value["channel"]["name"]))
        .unwrap_or_default();
    let avatar_url = avatar_from(value);
    let live = value["livestream"].is_object() || value["is_live"].as_bool().unwrap_or(false);

    Some(SearchResult {
        slug,
        display_name,
        avatar_url,
        live,
    })
}
