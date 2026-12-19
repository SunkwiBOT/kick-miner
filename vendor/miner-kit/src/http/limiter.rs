// ! One rate limiter per egress (the direct connection, or a specific
// configured proxy), shared by every account that sends through it: a 429
// on any one of them pauses every request sharing that egress together,
// honoring `Retry-After` when the server sends one, instead of each
// account blindly retrying into the same limit on its own schedule.
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use rand::RngExt;
use tokio::time::Instant;

const BASE_BACKOFF: Duration = Duration::from_secs(5);
// ! A firewall's refusal lasts longer than a rate limit: asking again within seconds is what
// turns a temporary block into a ban.
const BLOCKED_BACKOFF: Duration = Duration::from_secs(60);
const MAX_BACKOFF: Duration = Duration::from_secs(5 * 60);
const MAX_BACKOFF_SHIFT: u32 = 6;
// ! The longest a request is held for a pause to lift: a longer pause turns
// it away at once, so the caller's loop keeps serving what does not go
// through this egress's limit and asks again on its next pass.
const MAX_HOLD: Duration = Duration::from_secs(5);
// ! Each held request resumes at its own moment within this window after
// the pause lifts, never all of them at the same instant.
const RESUME_SPREAD: Duration = Duration::from_secs(3);

struct State {
    paused_until: Option<Instant>,
    started: Instant,
    blocked: bool,
    // ! Pauses started since the last request that got through: doubles
    // the backoff when the server sends no `Retry-After` of its own, reset
    // once a request admitted after the last pause succeeds.
    consecutive: u32,
}

// ! The egress is paused for longer than a request is held: nothing left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paused;

// ! When a request was let through: the answer to one that left before a
// pause says nothing about whether that pause worked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admission(Instant);

pub struct EgressLimiter {
    // ! Never a credential: only the egress's own address, for the pause log line.
    label: String,
    state: Mutex<State>,
}

impl EgressLimiter {
    fn new(label: String) -> Self {
        Self {
            label,
            state: Mutex::new(State {
                paused_until: None,
                started: Instant::now(),
                blocked: false,
                consecutive: 0,
            }),
        }
    }

    // ! Called right before a request leaves, so an account cannot slip one
    // in while the pause another account's 429 triggered is still active. A
    // pause about to lift is waited out, each request with its own jitter;
    // a longer one answers `Paused` at once.
    pub async fn admit(&self) -> Result<Admission, Paused> {
        loop {
            let until = self.paused_until();
            let now = Instant::now();

            let Some(until) = until.filter(|until| *until > now) else {
                return Ok(Admission(now));
            };

            if until - now > MAX_HOLD {
                return Err(Paused);
            }

            let jitter = rand::rng().random_range(Duration::ZERO..RESUME_SPREAD);

            tokio::time::sleep_until(until + jitter).await;

            // ! Another 429 may have pushed the pause further meanwhile.
            if self.paused_until() == Some(until) {
                return Ok(Admission(Instant::now()));
            }
        }
    }

    fn paused_until(&self) -> Option<Instant> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .paused_until
    }

    // ! One pause per burst of 429s: the answers to requests that had
    // already left when the pause started neither extend nor escalate it,
    // unless one carries a longer `Retry-After`. Without one, each new
    // pause doubles the wait since the last success; either way capped at
    // `MAX_BACKOFF`. Logs once per pause started or extended.
    pub fn pause(&self, retry_after: Option<Duration>) {
        self.hold(retry_after, BASE_BACKOFF, false);
    }

    // ! A firewall refused a request: the same shared pause, from a longer
    // base, doubling the same way.
    pub fn block(&self) {
        self.hold(None, BLOCKED_BACKOFF, true);
    }

    // ! The pause in force, if any, began with a firewall block: a request it turns away was
    // blocked as much as the one that started it.
    pub fn blocked(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        state.blocked
            && state
                .paused_until
                .is_some_and(|until| until > Instant::now())
    }

    fn hold(&self, retry_after: Option<Duration>, base: Duration, blocked: bool) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        let active = state.paused_until.is_some_and(|until| until > now);

        if !active {
            state.consecutive = state.consecutive.saturating_add(1);
            state.started = now;
            state.blocked = false;
        }

        let wait = retry_after
            .unwrap_or_else(|| backoff_for(state.consecutive, base))
            .min(MAX_BACKOFF);
        let until = if retry_after.is_some() {
            now + wait
        } else {
            state.started + wait
        };
        let extended = state.paused_until.is_none_or(|existing| until > existing);

        if extended {
            state.paused_until = Some(until);
        }

        state.blocked |= blocked;

        drop(state);

        if extended {
            tracing::warn!(
                egress = %self.label,
                pause_secs = (until - now).as_secs(),
                "{}: pausing every request sharing this egress",
                if blocked { "blocked" } else { "rate limited (429)" },
            );
        }
    }

    // ! A request let through after the last pause got its answer: the next
    // 429 on this egress starts the backoff over, rather than compounding on
    // a streak that already ended.
    pub fn on_success(&self, admitted: Admission) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.paused_until.is_none_or(|until| admitted.0 >= until) {
            state.consecutive = 0;
        }
    }
}

fn backoff_for(consecutive: u32, base: Duration) -> Duration {
    let shift = consecutive.saturating_sub(1).min(MAX_BACKOFF_SHIFT);

    (base * (1 << shift)).min(MAX_BACKOFF)
}

static REGISTRY: LazyLock<Mutex<HashMap<Option<String>, Arc<EgressLimiter>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

// ! One limiter per distinct egress, process-wide: every account whose
// settings resolve to the same proxy address (or to none, the direct
// connection) shares it. `proxy`: the trimmed address as configured, not
// the parsed `reqwest::Proxy` (which carries any embedded credentials).
pub fn limiter_for(proxy: Option<&str>) -> Arc<EgressLimiter> {
    let proxy = proxy.map(str::trim).filter(|p| !p.is_empty());
    let key = proxy.map(str::to_owned);

    REGISTRY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(key)
        .or_insert_with(|| Arc::new(EgressLimiter::new(proxy_label(proxy))))
        .clone()
}

// ! Never the raw address: it can carry a username and password.
fn proxy_label(proxy: Option<&str>) -> String {
    let Some(proxy) = proxy else {
        return "direct".to_owned();
    };

    url::Url::parse(proxy)
        .ok()
        .map(|url| {
            let port = url.port().map(|p| format!(":{p}")).unwrap_or_default();

            format!(
                "{}://{}{port}",
                url.scheme(),
                url.host_str().unwrap_or("proxy"),
            )
        })
        .unwrap_or_else(|| "proxy".to_owned())
}
