use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, AUTHORIZATION, CONTENT_TYPE, ORIGIN, REFERER,
};
use reqwest::{Method, StatusCode};
use reqwest_websocket::Upgrade as _;
use serde_json::Value;
use tokio::sync::{Semaphore, SemaphorePermit};
use zeroize::Zeroizing;

use super::{KICK_ORIGIN, WEBSOCKETS_ORIGIN, WEB_ORIGIN, X_CLIENT_TOKEN};
use crate::config::ProxyScheme;
use crate::error::{Error, NetworkErrorKind, Result};
use crate::requests::{address_target, RequestKind, RequestLog, SocketEvent};
use miner_kit::http::limiter::Admission;
use miner_kit::http::{Reach, ReadError};
use miner_kit::pace::spread_retry;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_CONCURRENT: usize = 6;
const MAX_BODY: usize = 8 * 1024 * 1024;
const ATTEMPTS: u32 = 3;
// ! The reference of a request held back by a block on its egress: it never left.
const PAUSED_BY_BLOCK: &str = "held back while this address is blocked";
const BACKOFF: Duration = Duration::from_millis(400);

pub type Socket = reqwest_websocket::WebSocket;

pub struct KickHttp {
    client: reqwest::Client,
    socket_client: reqwest::Client,
    proxied: bool,
    requests: RequestLog,
    concurrent: Semaphore,
    // ! Shared with every other account sending through this same egress
    // (direct, or this same proxy): a 429 on any of them pauses them all.
    limiter: Arc<miner_kit::http::EgressLimiter>,
    reach: Reach,
    pub(crate) channel_reads: Arc<super::channels::ChannelReads>,
}

impl KickHttp {
    pub fn new(proxy: Option<&str>, requests: RequestLog) -> Result<Self> {
        let proxy_address = proxy.map(str::trim).filter(|p| !p.is_empty());
        let proxy = proxy_address.map(parse_proxy).transpose()?;
        let build = |http1_only: bool| {
            let mut headers = HeaderMap::new();

            headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
            headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.9"));

            let mut builder = reqwest::Client::builder()
                .default_headers(headers)
                .user_agent(USER_AGENT)
                .timeout(REQUEST_TIMEOUT)
                .gzip(true);

            if let Some(proxy) = proxy.clone() {
                builder = builder.proxy(proxy);
            }

            // ! The websocket library fails if the server picks HTTP/2 for the upgrade.
            if http1_only {
                builder = builder.http1_only();
            }

            builder.build().map_err(|error| {
                tracing::warn!(%error, "the Kick HTTP client could not be built");

                Error::Transport(NetworkErrorKind::Other)
            })
        };

        Ok(Self {
            client: build(false)?,
            socket_client: build(true)?,
            proxied: proxy.is_some(),
            requests,
            concurrent: Semaphore::new(MAX_CONCURRENT),
            limiter: miner_kit::http::limiter_for(proxy_address),
            reach: Reach::default(),
            channel_reads: super::channels::ChannelReads::for_egress(proxy_address),
        })
    }

    pub fn proxied(&self) -> bool {
        self.proxied
    }

    pub fn data_blocked(&self) -> bool {
        self.reach.data_blocked()
    }

    // ! The account's Drops come from `WEB_ORIGIN`, its sign-in is checked on `KICK_ORIGIN`.
    fn reached(&self, url: &str, answered: bool) {
        if url.starts_with(WEB_ORIGIN) {
            self.reach.data(answered);
        } else if let Some(address) = [KICK_ORIGIN, WEBSOCKETS_ORIGIN]
            .into_iter()
            .find(|origin| url.starts_with(origin))
        {
            self.reach.elsewhere(address, answered);
        }
    }

    async fn permit(&self) -> SemaphorePermit<'_> {
        self.concurrent
            .acquire()
            .await
            .expect("semaphore is never closed")
    }

    fn request(&self, method: Method, url: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, url)
            .header(ORIGIN, KICK_ORIGIN)
            .header(REFERER, format!("{KICK_ORIGIN}/"))
            .header("X-Client-Token", X_CLIENT_TOKEN)
    }

    // ! Every account on this egress shares one pause: one of them already
    // hitting a 429 holds this request back too, instead of it going out
    // blind into the same limit. A long pause answers like a 429 at once,
    // before the request is logged as sent: the account's loop keeps going
    // (its watch sockets do not go through here) and asks again next pass.
    async fn admit(&self) -> Result<Admission> {
        self.limiter.admit().await.map_err(|_| {
            if self.limiter.blocked() {
                Error::Blocked(PAUSED_BY_BLOCK.to_owned())
            } else {
                Error::Status(StatusCode::TOO_MANY_REQUESTS)
            }
        })
    }

    async fn send_once(
        &self,
        admitted: Admission,
        method: Method,
        url: &str,
        token: Option<&str>,
        body: Option<&Value>,
        headers: &[(&'static str, String)],
    ) -> Result<Value> {
        let _permit = self.permit().await;
        let mut request = self.request(method, url);

        if let Some(token) = token {
            request = request.header(AUTHORIZATION, format!("Bearer {token}"));
        }

        for (name, value) in headers {
            request = request.header(*name, value);
        }

        if let Some(body) = body {
            request = request.json(body);
        }

        let sent = request.send().await;

        if sent.is_err() {
            self.reached(url, false);
        }

        let response = sent?;
        let status = response.status();

        // ! Kick's own clock, measured on every answer whatever its status:
        // comparisons against a time a server itself stamped use this, not a
        // silently drifting local one.
        if let Some(date) = response
            .headers()
            .get(reqwest::header::DATE)
            .and_then(|value| value.to_str().ok())
        {
            miner_kit::clock::shared().observe_date_header(date);
        }

        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse().ok())
                .map(Duration::from_secs);

            self.limiter.pause(retry_after);
        }

        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let read = miner_kit::http::read_bounded(response, MAX_BODY).await;

        // ! An answer cut on its way is no answer: some networks let only its start through.
        self.reached(url, !matches!(read, Err(ReadError::Transport(_))));

        let bytes = read?;
        let answer = parse_answer(status, &content_type, &bytes);

        // ! A firewall block holds every account on this egress back together, like a 429:
        // asking into it again at once is what turns a block into a ban.
        match &answer {
            Err(Error::Blocked(_)) => self.limiter.block(),
            _ if status.is_success() => self.limiter.on_success(admitted),
            _ => {}
        }

        answer
    }

    // ! `mutate` sends once, win or lose: a claim resent after a lost answer
    // could be taken by Kick twice. A read retries transient failures only.
    // Every call is recorded in the request log under `kind`, attributed to
    // `account_id` when the call is made on an account's own behalf.
    #[allow(clippy::too_many_arguments)]
    pub async fn send(
        &self,
        method: Method,
        url: &str,
        token: Option<&str>,
        body: Option<&Value>,
        mutate: bool,
        kind: RequestKind,
        account_id: Option<&str>,
    ) -> Result<Value> {
        self.send_with_headers(method, url, token, body, &[], mutate, kind, account_id)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn send_with_headers(
        &self,
        method: Method,
        url: &str,
        token: Option<&str>,
        body: Option<&Value>,
        headers: &[(&'static str, String)],
        mutate: bool,
        kind: RequestKind,
        account_id: Option<&str>,
    ) -> Result<Value> {
        let target = address_target(url);

        if mutate {
            let admitted = self.admit().await?;

            let pending = self
                .requests
                .start(kind, target)
                .method(&method)
                .account(account_id);

            return match self
                .send_once(admitted, method, url, token, body, headers)
                .await
            {
                Ok(value) => {
                    pending.succeeded(None);

                    Ok(value)
                }
                Err(error) => {
                    pending.failed(&error);

                    Err(error)
                }
            };
        }

        let mut attempt = 1;

        loop {
            let admitted = self.admit().await?;

            let pending = self
                .requests
                .start(kind, target.clone())
                .method(&method)
                .account(account_id);

            match self
                .send_once(admitted, method.clone(), url, token, body, headers)
                .await
            {
                Ok(value) => {
                    pending.succeeded(None);

                    return Ok(value);
                }
                Err(error) if transient(&error) && attempt < ATTEMPTS => {
                    pending.failed(&error);
                    tokio::time::sleep(spread_retry(BACKOFF * attempt)).await;
                    attempt += 1;
                }
                Err(error) => {
                    pending.failed(&error);

                    return Err(error);
                }
            }
        }
    }

    pub async fn connect_socket(
        &self,
        url: &str,
        account_id: Option<&str>,
        kind: RequestKind,
        label: &str,
    ) -> Result<Socket> {
        let _permit = self.permit().await;
        let pending = self
            .requests
            .start(kind, address_target(url))
            .account(account_id)
            .socket(SocketEvent::Connect);
        let sent = tokio::time::timeout(
            CONNECT_TIMEOUT,
            self.socket_client
                .get(url)
                .header(ORIGIN, KICK_ORIGIN)
                .upgrade()
                .send(),
        )
        .await;
        let response = match sent {
            Ok(Ok(response)) => response,
            Ok(Err(error)) => {
                let error = socket_error(&format!("{label} connect"), error);

                pending.failed(&error);

                return Err(error);
            }
            Err(_) => {
                let error = Error::Transport(NetworkErrorKind::Timeout);

                pending.failed(&error);

                return Err(error);
            }
        };

        match response.into_websocket().await {
            Ok(socket) => {
                pending.succeeded(None);

                Ok(socket)
            }
            Err(error) => {
                let error = socket_error(&format!("{label} upgrade"), error);

                pending.failed(&error);

                Err(error)
            }
        }
    }
}

#[derive(Clone)]
pub struct KickClient {
    pub http: Arc<KickHttp>,
    pub user_id: u64,
    pub username: String,
    pub account_id: Option<String>,
    token: Arc<Zeroizing<String>>,
}

impl KickClient {
    pub fn new(
        http: Arc<KickHttp>,
        user_id: u64,
        username: String,
        token: String,
        account_id: Option<String>,
    ) -> Self {
        Self {
            http,
            user_id,
            username,
            account_id,
            token: Arc::new(Zeroizing::new(token)),
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub async fn get(&self, url: &str) -> Result<Value> {
        let token = self.token();

        self.http
            .send(
                Method::GET,
                url,
                Some(token),
                None,
                false,
                RequestKind::Api,
                self.account_id.as_deref(),
            )
            .await
    }

    pub async fn get_with_headers(
        &self,
        url: &str,
        headers: &[(&'static str, String)],
    ) -> Result<Value> {
        let token = self.token();

        self.http
            .send_with_headers(
                Method::GET,
                url,
                Some(token),
                None,
                headers,
                false,
                RequestKind::Api,
                self.account_id.as_deref(),
            )
            .await
    }
}

fn parse_answer(status: StatusCode, content_type: &str, bytes: &[u8]) -> Result<Value> {
    if status == StatusCode::UNAUTHORIZED {
        return Err(Error::Unauthorized);
    }

    let parsed: Option<Value> = content_type
        .to_ascii_lowercase()
        .contains("json")
        .then(|| serde_json::from_slice(bytes).ok())
        .flatten();

    if let Some(body) = &parsed {
        if let Some(reference) = waf_json_block(body) {
            return Err(Error::Blocked(reference));
        }
    } else if waf_html_challenge(bytes) {
        return Err(Error::Blocked("html challenge".to_owned()));
    }

    if status.is_success() {
        return parsed.ok_or_else(|| Error::InvalidResponse("the answer was not JSON".into()));
    }

    // ! A drop claim Kick turns down answers 400 with its reason in the body
    // (`{"data":{"type":"INVALID_CLAIM","connect_url":…}}`); a prediction vote Kick turns down
    // answers 400 with its reason in `message` instead (`INVALID_ARGUMENT`: not enough points,
    // `Invalid request`: already voted or the prediction locked). Kept so each caller can tell
    // its own refusals apart.
    if status == StatusCode::BAD_REQUEST {
        if let Some(body) =
            parsed.filter(|body| body["data"]["type"].is_string() || body["message"].is_string())
        {
            return Err(Error::Rejected(status, body.to_string()));
        }
    }

    // ! Kick's own backend also answers a guest-only 403 with a plain
    // `{"data":{"type":"Forbidden"}}` for an endpoint that needs a session:
    // that is not the WAF, already handled above, so a 403 reaching here is
    // never retried, only reported.
    Err(Error::Status(status))
}

fn retried_status(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

pub fn transient(error: &Error) -> bool {
    match error {
        Error::Status(status) => retried_status(*status),
        Error::Transport(kind) => *kind == NetworkErrorKind::Timeout,
        _ => false,
    }
}

// ! The envelope Kick's WAF answers a blocked request with: extracts the
// reference id Kick attaches, so a report can quote it.
fn waf_json_block(body: &Value) -> Option<String> {
    if body.get("error").and_then(Value::as_str) != Some("Request blocked by security policy.") {
        return None;
    }

    Some(
        body.get("reference")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    )
}

// ! The WAF also answers some transports with a plain
// HTML challenge page instead of the JSON envelope above.
fn waf_html_challenge(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes).to_ascii_lowercase();

    text.contains("<html")
        && (text.contains("cf-chl")
            || text.contains("just a moment")
            || text.contains("checking your browser"))
}

// ! The library's own text only names the layer ("reqwest error"): the cause is one level down.
pub fn socket_error(context: &str, error: reqwest_websocket::Error) -> Error {
    match error {
        reqwest_websocket::Error::Reqwest(error) => Error::from(error),
        other => match std::error::Error::source(&other) {
            Some(cause) => Error::Network(format!("{context}: {cause}")),
            None => Error::Network(format!("{context}: {other}")),
        },
    }
}

// ! A one-off request through a candidate proxy, timed: used only by the
// settings page's "test this proxy" button, never by the mining engine
// itself (which builds its own long-lived `KickHttp` per account).
pub async fn test_proxy(proxy: &str, requests: RequestLog) -> Result<Duration> {
    let http = KickHttp::new(Some(proxy), requests)?;
    let started = std::time::Instant::now();

    http.send(
        Method::GET,
        &format!("{KICK_ORIGIN}/api/v2/channels/kick"),
        None,
        None,
        false,
        RequestKind::ProxyTest,
        None,
    )
    .await?;

    Ok(started.elapsed())
}

// ! No message quotes the URL, nor its scheme: without one, `user:password@host` reads as scheme `user`.
pub fn parse_proxy(url: &str) -> Result<reqwest::Proxy> {
    let parsed =
        url::Url::parse(url).map_err(|_| Error::InvalidProxy("the proxy is not a URL".into()))?;

    if !ProxyScheme::ALL
        .iter()
        .any(|scheme| scheme.as_str() == parsed.scheme())
    {
        return Err(Error::InvalidProxy(
            "the proxy scheme is not supported".into(),
        ));
    }

    if parsed.host_str().is_none() {
        return Err(Error::InvalidProxy("proxy URL has no host".into()));
    }

    reqwest::Proxy::all(parsed.as_str())
        .map_err(|_| Error::InvalidProxy("the HTTP client refused the proxy".into()))
}

pub fn trim_and_validate_proxy(proxy: &str) -> Result<String> {
    let proxy = proxy.trim().to_owned();

    if !proxy.is_empty() {
        parse_proxy(&proxy)?;
    }

    Ok(proxy)
}
