use reqwest::{Method, StatusCode};

use super::http::KickHttp;
use super::types::unwrap_data;
use super::KICK_ORIGIN;
use crate::error::{Error, Result};
use crate::requests::RequestKind;

// ! `GET /api/v2/channels/{slug}/points` → `data.points`; 404 if the channel
// runs no points programme at all, told apart from a real network failure.
pub async fn balance(
    http: &KickHttp,
    token: &str,
    slug: &str,
    account_id: Option<&str>,
) -> Result<Option<i64>> {
    let address = format!("{KICK_ORIGIN}/api/v2/channels/{slug}/points");

    match http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await
    {
        Ok(body) => parse_balance(&body).map(Some),
        Err(Error::Status(status)) if status == StatusCode::NOT_FOUND => Ok(None),
        Err(error) => Err(error),
    }
}

fn parse_balance(body: &serde_json::Value) -> Result<i64> {
    unwrap_data(body)["points"]
        .as_i64()
        .ok_or_else(|| Error::InvalidResponse("no channel points balance".into()))
}

// ! Kick's `/me` schema is undocumented: every key this is known to surface
// across open clients is checked, recursively, since which ones a given
// response actually carries is not fixed.
const SUBSCRIBED_BOOL_KEYS: [&str; 7] = [
    "is_subscribed",
    "subscribed",
    "is_subscriber",
    "subscriber",
    "subscription_active",
    "is_subscription_active",
    "viewer_is_subscribed",
];

const SUBSCRIBED_STATUS_KEYS: [&str; 3] = ["subscription_status", "subscriber_status", "status"];

fn subscribed_in(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            for key in SUBSCRIBED_BOOL_KEYS {
                if map.get(key).and_then(serde_json::Value::as_bool) == Some(true) {
                    return true;
                }
            }

            for key in SUBSCRIBED_STATUS_KEYS {
                if map.get(key).and_then(serde_json::Value::as_str) == Some("active") {
                    return true;
                }
            }

            map.values().any(subscribed_in)
        }
        serde_json::Value::Array(items) => items.iter().any(subscribed_in),
        _ => false,
    }
}

pub async fn subscribed(
    http: &KickHttp,
    token: &str,
    slug: &str,
    account_id: Option<&str>,
) -> Result<bool> {
    let address = format!("{KICK_ORIGIN}/api/v2/channels/{slug}/me");

    match http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Api,
            account_id,
        )
        .await
    {
        Ok(body) => Ok(subscribed_in(&body)),
        Err(Error::Status(status))
            if status == StatusCode::NOT_FOUND || status == StatusCode::FORBIDDEN =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}
