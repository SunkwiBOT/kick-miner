// ! A list read from the product API on a schedule (the catalogue, the badges):
// a free 304 when nothing changed, the account token when signed in,
// the last answer kept for the next start, a manual refresh under its own
// cooldown, `Retry-After` honoured, and never more often than the API's
// advertised allowance (`ratelimit-policy`) lets this caller.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::{Notify, RwLock};

use crate::account::{AccessToken, Session};
use crate::http::{read_bounded, ReadError, Route};
use crate::requests::{address_target, RequestKind, RequestLog};
use crate::store::Settings;
use crate::sync::{locked, read_locked, write_locked};

const CACHE_MAX_AGE: SignedDuration = SignedDuration::from_hours(7 * 24);
const MAX_BYTES: usize = 16 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(30);
const RETRY_AFTER_MAX: Duration = Duration::from_secs(3600);
// ! A list that keeps failing is asked half as often after each failure, never less than hourly.
const FAILED_WAIT_MAX: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkFailure {
    Connect,
    Timeout,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FeedError {
    #[error("too many refreshes: wait a moment")]
    RateLimited,
    #[error("the product API answered with status {0}")]
    Status(StatusCode),
    #[error("network error: {0:?}")]
    Network(NetworkFailure),
    #[error("unexpected answer: {0}")]
    Invalid(String),
    #[error("the account proxy is set but cannot be used")]
    ProxyUnusable,
}

impl From<reqwest::Error> for FeedError {
    // ! Never keeps the URL.
    fn from(error: reqwest::Error) -> Self {
        if let Some(status) = error.status() {
            return Self::Status(status);
        }

        Self::Network(if error.is_timeout() {
            NetworkFailure::Timeout
        } else if error.is_connect() {
            NetworkFailure::Connect
        } else {
            NetworkFailure::Other
        })
    }
}

impl From<ReadError> for FeedError {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::TooLarge => Self::Invalid(error.to_string()),
            ReadError::Transport(error) => error.into(),
        }
    }
}

// ! Where a session comes from: the app's account link, while unlocked.
pub trait SessionSource: Send + Sync {
    fn session(&self) -> Option<Session>;
}

impl<S, P> SessionSource for crate::account::link::Link<S, P>
where
    S: crate::account::link::LinkStore,
    P: Clone + Send + Sync + 'static,
{
    fn session(&self) -> Option<Session> {
        crate::account::link::Link::session(self)
    }
}

pub trait FeedAnswer: Default + Serialize + DeserializeOwned + Send + Sync + 'static {
    type Kind: RequestKind;

    const NAME: &'static str;
    const CACHE_KEY: &'static str;
    const KIND: Self::Kind;
    // ! The app's own cadence: the soonest it reads the list again. The
    // allowance the API advertises to this caller can only make it later.
    const REFRESH_INTERVAL: Duration;
    const MANUAL_REFRESH_GAP: Duration;

    fn parse(payload: &Value) -> Result<Self, FeedError>;
    fn count(&self) -> usize;
    fn fetched_at(&self) -> Option<Timestamp>;
    fn mark_fetched(&mut self, at: Timestamp);
    fn set_problem(&mut self, problem: Option<&FeedError>);
    fn mark_next_refresh(&mut self, _at: Option<Timestamp>) {}
    // ! The gap between two calls the API's last `ratelimit-policy` allows
    // this caller (anonymous or signed in), kept with the answer so the
    // next start waits as long.
    fn allowance(&self) -> Option<Duration>;
    fn set_allowance(&mut self, allowance: Option<Duration>);
    // ! A list with no finer-grained state to compare against counts every
    // new answer as changed; one whose embedded live lists refresh every
    // cycle without a real change compares its own part.
    fn meaningfully_changed(&self, _previous: &Self) -> bool {
        true
    }
}

// ! The automatic schedule: the app's cadence, or the API's allowance when it is longer.
pub fn refresh_interval<T: FeedAnswer>(answer: &T) -> Duration {
    answer.allowance().map_or(T::REFRESH_INTERVAL, |allowed| {
        allowed.max(T::REFRESH_INTERVAL)
    })
}

fn manual_refresh_gap<T: FeedAnswer>(answer: &T) -> Duration {
    answer.allowance().map_or(T::MANUAL_REFRESH_GAP, |allowed| {
        allowed.max(T::MANUAL_REFRESH_GAP)
    })
}

// ! `ratelimit-policy` as the product API writes it (`1;w=300`, one call per
// 300 seconds), several policies comma-separated: the strictest one wins.
pub fn policy_interval(value: &str) -> Option<Duration> {
    value
        .split(',')
        .filter_map(|policy| {
            let mut parts = policy.split(';').map(str::trim);
            let limit = parts
                .next()?
                .parse::<u64>()
                .ok()
                .filter(|limit| *limit > 0)?;
            let window = parts
                .find_map(|part| part.strip_prefix("w="))?
                .parse::<u64>()
                .ok()?;

            Some(Duration::from_secs(window.div_ceil(limit)).min(RETRY_AFTER_MAX))
        })
        .max()
}

pub struct FeedClient<T: FeedAnswer> {
    // ! Replaced whole when the account proxy setting changes; the
    // tag below survives it, so the next read can still be a free 304.
    // `None` while the route is blocked.
    client: std::sync::RwLock<Option<reqwest::Client>>,
    agent: String,
    url: String,
    requests: RequestLog<T::Kind>,
    headers: Vec<(&'static str, String)>,
    // ! A 304 answer costs no request of the quota.
    tag: Mutex<Option<String>>,
    answer: PhantomData<fn() -> T>,
    sessions: Option<Arc<dyn SessionSource>>,
}

pub enum Fetched<T> {
    New(T),
    Unchanged,
}

pub struct Fetch<T> {
    pub result: Result<Fetched<T>, FeedError>,
    pub retry_after: Duration,
    pub allowance: Option<Duration>,
}

impl<T: FeedAnswer> FeedClient<T> {
    // ! `route` is the app's account proxy setting at start.
    pub fn new(
        url: &str,
        requests: RequestLog<T::Kind>,
        agent: &str,
        headers: &[(&'static str, String)],
        route: &Route,
        sessions: Option<Arc<dyn SessionSource>>,
    ) -> Result<Self, FeedError> {
        Ok(Self {
            client: std::sync::RwLock::new(http_client(agent, route)?),
            agent: agent.to_owned(),
            url: url.to_owned(),
            requests,
            headers: headers.to_vec(),
            tag: Mutex::new(None),
            answer: PhantomData,
            sessions,
        })
    }

    // ! Built apart from `use_client` so a caller can refuse a proxy
    // before committing anything else; `None` for a blocked route.
    pub fn routed_client(&self, route: &Route) -> Result<Option<reqwest::Client>, FeedError> {
        http_client(&self.agent, route)
    }

    pub fn use_client(&self, client: Option<reqwest::Client>) {
        *write_locked(&self.client) = client;
    }

    // ! A token refused once is renewed and the request sent again; one that
    // cannot be had (signed out, revoked) leaves the request anonymous. The
    // answer also tells the session whether the product API is reachable.
    pub async fn fetch(&self) -> Fetch<T> {
        let Some(session) = self.sessions.as_ref().and_then(|source| source.session()) else {
            return self.fetch_as(None).await;
        };
        let token = bearer(session.access_token().await);
        let mut fetch = self.fetch_as(token.as_ref()).await;

        if let (Some(token), Err(FeedError::Status(StatusCode::UNAUTHORIZED))) =
            (&token, &fetch.result)
        {
            let renewed = bearer(session.renew_rejected(token).await);

            fetch = self.fetch_as(renewed.as_ref()).await;
        }

        track(&session, &fetch.result);

        fetch
    }

    async fn fetch_as(&self, token: Option<&AccessToken>) -> Fetch<T> {
        let mut retry_after = Duration::ZERO;
        let mut allowance = None;
        let result = async {
            let tag = locked(&self.tag).clone();
            let client = read_locked(&self.client)
                .clone()
                .ok_or(FeedError::ProxyUnusable)?;
            let mut request = client.get(&self.url).header("Accept", "application/json");

            if let Some(token) = token {
                request = request.bearer_auth(token.expose());
            }

            for (name, value) in &self.headers {
                request = request.header(*name, value);
            }

            if let Some(tag) = &tag {
                request = request.header("If-None-Match", tag);
            }

            let response = self
                .requests
                .start(T::KIND, address_target(&self.url))
                .expecting(&[StatusCode::NOT_MODIFIED])
                .send(request)
                .await?;

            for name in ["ratelimit-reset", "retry-after"] {
                if let Some(seconds) = response
                    .headers()
                    .get(name)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<u64>().ok())
                {
                    retry_after =
                        retry_after.max(Duration::from_secs(seconds).min(RETRY_AFTER_MAX));
                }
            }

            allowance = response
                .headers()
                .get("ratelimit-policy")
                .and_then(|v| v.to_str().ok())
                .and_then(policy_interval);

            let status = response.status();

            if status == StatusCode::NOT_MODIFIED && tag.is_some() {
                return Ok(Fetched::Unchanged);
            }

            if status == StatusCode::TOO_MANY_REQUESTS {
                return Err(FeedError::RateLimited);
            }

            if !status.is_success() {
                return Err(FeedError::Status(status));
            }

            let tag = response
                .headers()
                .get(reqwest::header::ETAG)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let body = read_bounded(response, MAX_BYTES).await?;
            let payload: Value = serde_json::from_slice(&body)
                .map_err(|error| FeedError::Invalid(error.to_string()))?;
            let answer = T::parse(&payload)?;

            *locked(&self.tag) = tag;

            Ok(Fetched::New(answer))
        }
        .await;

        Fetch {
            result,
            retry_after,
            allowance,
        }
    }

    fn forget_tag(&self) {
        *locked(&self.tag) = None;
    }
}

fn bearer(token: Result<AccessToken, crate::account::Error>) -> Option<AccessToken> {
    match token {
        Ok(token) => Some(token),
        Err(crate::account::Error::SignedOut | crate::account::Error::Revoked) => None,
        Err(error) => {
            tracing::debug!(%error, "list read without the account token");

            None
        }
    }
}

fn track<T>(session: &Session, result: &Result<Fetched<T>, FeedError>) {
    match result {
        Ok(_) => {
            session.mark_reachable();
            session.set_last_catalogue_at(Timestamp::now());
        }
        Err(FeedError::Network(_) | FeedError::ProxyUnusable) => session.mark_unreachable(),
        Err(FeedError::Status(
            StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT,
        )) => session.mark_unreachable(),
        Err(_) => session.mark_reachable(),
    }
}

fn http_client(agent: &str, route: &Route) -> Result<Option<reqwest::Client>, FeedError> {
    let builder = reqwest::Client::builder()
        .user_agent(agent)
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .gzip(true);

    Ok(route
        .client(builder)
        .map(|builder| builder.build())
        .transpose()?)
}

pub struct Refresh {
    pub result: Result<(usize, bool), FeedError>,
    pub retry_after: Duration,
}

impl Refresh {
    // ! The automatic loop's next try: honours `retry-after` (even on a non-429 error, as
    // a floor under the regular interval), else the regular interval.
    pub fn wait(&self, refresh_interval: Duration) -> Duration {
        match self.result {
            Err(FeedError::RateLimited) if !self.retry_after.is_zero() => self.retry_after,
            _ => refresh_interval.max(self.retry_after),
        }
    }

    // ! The manual button's own cooldown: honours `retry-after` when the API gives one,
    // otherwise floors at the regular manual gap rather than the longer automatic interval.
    pub fn manual_wait(&self, manual_refresh_gap: Duration) -> Duration {
        match self.result {
            Err(FeedError::RateLimited) if !self.retry_after.is_zero() => self.retry_after,
            Err(FeedError::RateLimited) => manual_refresh_gap,
            Ok(_) => manual_refresh_gap.max(self.retry_after),
            Err(_) => Duration::ZERO,
        }
    }
}

pub struct Feed<T: FeedAnswer, S> {
    pub state: Arc<RwLock<T>>,
    pub client: FeedClient<T>,
    store: Arc<S>,
    fetching: tokio::sync::Mutex<()>,
    // ! A monotonic deadline: a wall-clock jump (suspend, time sync) can't stall or rush the
    // next refresh.
    next_manual: Mutex<tokio::time::Instant>,
    resync: Mutex<Duration>,
    failures: Mutex<u32>,
    notify: Notify,
    changed: Arc<Notify>,
}

fn after(at: Timestamp, wait: Duration) -> Duration {
    let due = at + SignedDuration::try_from(wait).unwrap_or_default();

    Duration::try_from(due.duration_since(Timestamp::now())).unwrap_or(Duration::ZERO)
}

impl<T: FeedAnswer, S: Settings> Feed<T, S> {
    // ! `kept` is the answer kept from the last start (`cached`).
    pub fn new(kept: T, client: FeedClient<T>, store: Arc<S>, changed: Arc<Notify>) -> Self {
        let next_manual = tokio::time::Instant::now()
            + kept
                .fetched_at()
                .map_or(Duration::ZERO, |at| after(at, manual_refresh_gap(&kept)));
        let resync = refresh_interval(&kept);

        Self {
            state: Arc::new(RwLock::new(kept)),
            client,
            store,
            fetching: tokio::sync::Mutex::new(()),
            next_manual: Mutex::new(next_manual),
            resync: Mutex::new(resync),
            failures: Mutex::new(0),
            notify: Notify::new(),
            changed,
        }
    }

    pub async fn first_wait(&self) -> Duration {
        let state = self.state.read().await;

        state
            .fetched_at()
            .map_or(Duration::ZERO, |at| after(at, refresh_interval(&*state)))
    }

    // ! The automatic schedule this caller has now (`refresh_interval`).
    pub async fn interval(&self) -> Duration {
        refresh_interval(&*self.state.read().await)
    }

    // ! One clock read: the duration left on the manual deadline, zero once it is due.
    fn time_left(&self) -> Duration {
        locked(&self.next_manual).saturating_duration_since(tokio::time::Instant::now())
    }

    // ! The caller changed (a sign-in, a sign-out): the next tick reads the list at once, whatever
    // deadline the last caller's allowance set; its answer brings the new caller's own allowance.
    pub fn wake(&self) {
        *locked(&self.next_manual) = tokio::time::Instant::now();
    }

    pub fn next_manual_refresh(&self) -> Timestamp {
        Timestamp::now() + SignedDuration::try_from(self.time_left()).unwrap_or_default()
    }

    // ! Woken by a manual refresh elsewhere: the wait it yields is the automatic
    // schedule's own, so the background loop resyncs to it instead of the manual gap.
    pub async fn resynced(&self) -> Duration {
        self.notify.notified().await;

        *locked(&self.resync)
    }

    async fn refresh(&self) -> (Refresh, Duration, Duration) {
        let fetch = self.client.fetch().await;
        let refresh = Refresh {
            result: self.apply(fetch.result, fetch.allowance).await,
            retry_after: fetch.retry_after,
        };
        let (interval, manual_gap) = {
            let state = self.state.read().await;

            (refresh_interval(&*state), manual_refresh_gap(&*state))
        };

        match &refresh.result {
            Ok((count, true)) => tracing::info!(count, "{} refreshed", T::NAME),
            Err(FeedError::RateLimited) => tracing::info!(
                retry_in_seconds = refresh.wait(interval).as_secs(),
                "{} refresh postponed: the API asks to wait, the last one is kept",
                T::NAME
            ),
            _ => {}
        }

        (refresh, interval, manual_gap)
    }

    // ! The log hears of a list's first failure and of its recovery, not of every retry.
    fn backed_off(&self, refresh: &Refresh, wait: Duration) -> Duration {
        let mut failures = locked(&self.failures);

        match &refresh.result {
            Err(FeedError::RateLimited) => wait,
            Err(error) => {
                *failures = failures.saturating_add(1);

                if *failures == 1 {
                    tracing::warn!(%error, "{} refresh failed, the last one is kept", T::NAME);
                } else {
                    tracing::debug!(%error, failures = *failures, "{} refresh failed again", T::NAME);
                }

                let doubled = wait.saturating_mul(1 << (*failures - 1).min(16));

                doubled.min(FAILED_WAIT_MAX.max(wait))
            }
            Ok(_) => {
                if std::mem::take(&mut *failures) > 0 {
                    tracing::info!("{} refresh works again", T::NAME);
                }

                wait
            }
        }
    }

    // ! One fetch under the lock: the manual cooldown and a 429's retry-after share this
    // deadline, so the background loop never skips the retry the API asked for. Returns
    // the automatic loop's next wait with it.
    async fn fetch_locked(&self) -> (Refresh, Duration) {
        let (refresh, interval, manual_gap) = self.refresh().await;
        let wait = self.backed_off(&refresh, refresh.wait(interval));

        *locked(&self.next_manual) = tokio::time::Instant::now() + refresh.manual_wait(manual_gap);

        self.state.write().await.mark_next_refresh(
            SignedDuration::try_from(wait)
                .ok()
                .map(|left| Timestamp::now() + left),
        );

        self.changed.notify_waiters();

        (refresh, wait)
    }

    // ! The background loop's tick: skipped while the deadline above still holds, whether
    // a manual refresh or a rate limit set it.
    pub async fn tick(&self) -> (Duration, Option<Refresh>) {
        let _one_at_a_time = self.fetching.lock().await;
        let left = self.time_left();

        if !left.is_zero() {
            return (left, None);
        }

        let (refresh, wait) = self.fetch_locked().await;

        (wait, Some(refresh))
    }

    // ! The manual refresh button or command: refused under the same deadline, and
    // resyncs the background loop to the automatic schedule this refresh set.
    pub async fn refresh_manual(&self) -> Result<(usize, bool), FeedError> {
        let _one_at_a_time = self.fetching.lock().await;

        if !self.time_left().is_zero() {
            return Err(FeedError::RateLimited);
        }

        let (refresh, wait) = self.fetch_locked().await;

        *locked(&self.resync) = wait;
        self.notify.notify_one();

        refresh.result
    }

    // ! A new allowance is kept with the answer even when the list itself is
    // unchanged, so the next start waits as long as the API asks.
    async fn apply(
        &self,
        fetched: Result<Fetched<T>, FeedError>,
        allowance: Option<Duration>,
    ) -> Result<(usize, bool), FeedError> {
        let mut state = self.state.write().await;
        let allowance = allowance.or_else(|| state.allowance());
        let new_allowance = allowance != state.allowance();

        let result = match fetched {
            Ok(Fetched::New(next)) if next.count() == 0 && state.count() > 0 => {
                // ! Forgotten with the empty answer, or the next read would get a 304 for it.
                self.client.forget_tag();

                let refused = FeedError::Invalid(format!("an empty {} came back", T::NAME));

                state.set_problem(Some(&refused));
                state.set_allowance(allowance);

                Err(refused)
            }
            Ok(Fetched::New(mut next)) => {
                let count = next.count();
                let changed = next.meaningfully_changed(&state);

                next.set_allowance(allowance);

                let json = serde_json::to_string(&next);

                *state = next;
                drop(state);

                if changed || new_allowance {
                    self.keep(json).await;
                }

                return Ok((count, changed));
            }
            Ok(Fetched::Unchanged) => {
                state.mark_fetched(Timestamp::now());
                state.set_problem(None);
                state.set_allowance(allowance);

                Ok((state.count(), false))
            }
            // ! A 429 is the API's schedule, not a failure: the list shows no problem for it,
            // and the loop waits its `Retry-After` before it reads again, with the same token.
            Err(FeedError::RateLimited) => {
                state.set_allowance(allowance);

                Err(FeedError::RateLimited)
            }
            Err(error) => {
                state.set_problem(Some(&error));
                state.set_allowance(allowance);

                Err(error)
            }
        };

        if new_allowance && state.count() > 0 {
            let json = serde_json::to_string(&*state);

            drop(state);
            self.keep(json).await;
        }

        result
    }

    async fn keep(&self, json: serde_json::Result<String>) {
        let store = self.store.clone();
        let kept = match json {
            Ok(json) => tokio::task::spawn_blocking(move || store.set_setting(T::CACHE_KEY, &json))
                .await
                .unwrap_or_else(|error| Err(error.into())),
            Err(error) => Err(error.into()),
        };

        if let Err(error) = kept {
            tracing::warn!(%error, what = T::NAME, "list not kept for the next start");
        }
    }
}

// ! The answer kept from the last start, unless it is a week old or more.
pub fn cached<T: FeedAnswer>(store: &impl Settings) -> T {
    let kept = match store.setting(T::CACHE_KEY) {
        Ok(json) => json.and_then(|json| {
            serde_json::from_str::<T>(&json)
                .inspect_err(|error| {
                    tracing::warn!(%error, "kept {} unreadable, fetched again", T::NAME);
                })
                .ok()
        }),
        Err(error) => {
            tracing::warn!(%error, "kept {} unreadable", T::NAME);
            None
        }
    };
    let now = Timestamp::now();

    match kept {
        Some(list)
            if list
                .fetched_at()
                .is_some_and(|at| at <= now && now.duration_since(at) < CACHE_MAX_AGE) =>
        {
            tracing::info!(count = list.count(), "{} kept from the last start", T::NAME);
            list
        }
        _ => T::default(),
    }
}
