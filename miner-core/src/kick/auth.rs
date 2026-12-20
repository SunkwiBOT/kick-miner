use reqwest::Method;

use super::http::KickHttp;
use super::types::{text, unwrap_data};
use super::KICK_ORIGIN;
use crate::error::{Error, Result};
use crate::requests::RequestKind;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub struct Session {
    pub user_id: u64,
    pub username: String,
    pub avatar_url: Option<String>,
    // ! The slug of the account's own channel (`streamer_channel`), the id its channels go by.
    #[serde(default)]
    pub channel: Option<String>,
}

impl Session {
    // ! A session stored before its channel was read, or an answer naming none, falls back to
    // the slug Kick makes of the name: lower case, `-` for `_`. Kick's `username` keeps its
    // capitals (`Sunkwi` for the slug `sunkwi`): only the slug names the channel.
    pub fn own_channel(&self) -> String {
        self.channel.as_deref().map_or_else(
            || self.username.to_ascii_lowercase().replace('_', "-"),
            str::to_ascii_lowercase,
        )
    }
}

// ! A guest call to this endpoint answers `200 {}`,
// not 401: an empty body is as invalid a session as a real 401 would be.
pub async fn probe_session(
    http: &KickHttp,
    token: &str,
    account_id: Option<&str>,
) -> Result<Session> {
    let address = format!("{KICK_ORIGIN}/api/v1/user");
    let body = http
        .send(
            Method::GET,
            &address,
            Some(token),
            None,
            false,
            RequestKind::Auth,
            account_id,
        )
        .await?;
    session_from(unwrap_data(&body))
}

// ! A session the user hands over: one Kick refuses is that session being
// wrong (`InvalidToken`), not a running account's own session lapsing.
pub async fn submitted_session(http: &KickHttp, token: &str) -> Result<Session> {
    probe_session(http, token, None)
        .await
        .map_err(|error| match error {
            Error::Unauthorized => Error::InvalidToken,
            other => other,
        })
}

// ! `/api/v1/user` names the picture `profilepic` (`null` without one),
// unlike the channel pages' `profile_pic`. Only an empty answer is a guest:
// one with other fields is an answer this build cannot read, never a
// reason to stop every account.
pub(crate) fn session_from(data: &serde_json::Value) -> Result<Session> {
    if data.is_null() || data.as_object().is_some_and(serde_json::Map::is_empty) {
        return Err(Error::Unauthorized);
    }

    let unreadable = || Error::InvalidResponse("the session answer names no account".into());
    let user_id = data["id"].as_u64().ok_or_else(unreadable)?;
    let username = text(&data["username"]).ok_or_else(unreadable)?;

    Ok(Session {
        user_id,
        username,
        avatar_url: super::channels::avatar_from(data),
        channel: text(&data["streamer_channel"]["slug"]),
    })
}

// ! Accepts what people actually paste: a `Bearer …` header value, Kick's
// current `kat_…` session cookie value as-is, a raw `id|hash` (or
// percent-encoded `id%7Chash`, an older shape some tools still send), or a
// full cookie string containing `session_token=`.
pub fn parse_pasted_session(input: &str) -> Result<String> {
    let input = input.trim();

    if let Some(value) = cookie_value(input, "session_token") {
        return normalize_bearer(value);
    }

    if let Some(rest) = input
        .strip_prefix("Bearer ")
        .or_else(|| input.strip_prefix("bearer "))
    {
        return normalize_bearer(rest);
    }

    if input.starts_with("kat_")
        || input.contains('|')
        || input.contains("%7C")
        || input.contains("%7c")
    {
        return normalize_bearer(input);
    }

    Err(Error::InvalidToken)
}

fn cookie_value<'a>(input: &'a str, name: &str) -> Option<&'a str> {
    input
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix(name)?.strip_prefix('='))
}

// ! Kick's session cookie shape:
// `kat_` followed by a base64url string (letters, digits, `_`
// and `-`), sent back to Kick as-is as the bearer: no `id|hash` pair to
// validate or decode.
fn kick_session_token(value: &str) -> Option<&str> {
    let rest = value.strip_prefix("kat_")?;

    (!rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
    .then_some(value)
}

// ! The entire `id|hash` string, pipe included, is the bearer: sending only
// the hash half 403s every authenticated endpoint.
// Older shape, kept alongside the current `kat_…` cookie in case a tool still sends it.
fn normalize_bearer(raw: &str) -> Result<String> {
    let trimmed = raw.trim();

    if let Some(session) = kick_session_token(trimmed) {
        return Ok(session.to_owned());
    }

    let decoded = trimmed.replace("%7C", "|").replace("%7c", "|");
    let decoded = decoded.trim();
    let mut parts = decoded.splitn(2, '|');
    let id = parts.next().unwrap_or_default();
    let hash = parts.next().unwrap_or_default();

    if id.is_empty()
        || hash.is_empty()
        || !id.chars().all(|c| c.is_ascii_digit())
        // ! Header injection is not possible either way (the whole string is
        // sent as the bearer value, never split into a header name): this
        // only narrows what a legacy `id|hash` paste may contain.
        || !hash.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err(Error::InvalidToken);
    }

    Ok(decoded.to_owned())
}
