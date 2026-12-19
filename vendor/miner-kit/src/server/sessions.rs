// ! The cookie carries a random value; the server keeps only its SHA-256, so a
// memory dump never yields a usable cookie.

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use jiff::Timestamp;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::{Notify, RwLock};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::sync::locked;

// ! How the push channel closes when the session ends: on `SessionEnded`
// the page shows the sign-in instead of reconnecting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(repr(enum), rename_all = "SCREAMING_SNAKE_CASE")
)]
pub enum SocketClose {
    SessionEnded = 1008,
}

impl SocketClose {
    pub const fn code(self) -> u16 {
        self as u16
    }

    pub const fn reason(self) -> &'static str {
        match self {
            Self::SessionEnded => "session ended",
        }
    }
}

pub const MAX_SESSIONS: usize = 50;
// ! Its own cap, never shared with MAX_SESSIONS: every device an SSO signs
// in is a header session, and must not be able to evict a real cookie or
// bearer session by flooding the header with distinct values.
pub const MAX_HEADER_SESSIONS: usize = 50;
// ! Same reasoning, for distinct `mkt_…` tokens kept alive by an open stream.
pub const MAX_TOKEN_SESSIONS: usize = 50;
const SESSION_BYTES: usize = 32;
// ! Kept short, out of the in-app log buffer, and reused by the Settings
// card's "signed in as" text: the header value names a real person, shown
// back only where the server itself already logs or displays it.
pub const LOGGED_VALUE_MAX_CHARS: usize = 64;
// ! Bounded so a flood of distinct values cannot grow this forever: once
// full, the oldest logged value is forgotten first, and may be logged again.
const LOGGED_VALUES_MAX: usize = 1_000;

// ! `__Host-` makes the browser refuse the cookie unless it is `Secure`, on
// `Path=/` and without `Domain`: a page served over plain HTTP on the same
// host can neither read, plant nor overwrite it.
const PUBLIC_COOKIE_PREFIX: &str = "__Host-";

// ! `app` is the miner's own short prefix and the suffix is per install: two
// miners sharing one host (two ports, or both apps behind Home Assistant's
// ingress) never clash on the dashboard's cookie. Bound to the install, not
// the process: stable across restarts, so the browser's stored cookie is
// never suddenly orphaned by its own name changing.
pub fn cookie_name(app: &str, install_id: &str, public: bool) -> String {
    let hash = Sha256::digest(install_id.as_bytes());
    let suffix = hex::encode(&hash[..4]);
    let prefix = if public { PUBLIC_COOKIE_PREFIX } else { "" };

    format!("{prefix}{app}_session_{suffix}")
}

// ! The cookie's `Max-Age`, enforced here too: a stolen cookie dies with it.
// Also the upper bound for a bearer password session, a trusted-proxy header
// renewal and a `mkt_…` token that never expires: none of those outlives a
// month without the holder proving themselves again.
pub const SESSION_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
// ! Short on purpose: the header is re-checked on every request, so a push
// channel just forces a reconnect through the proxy at this deadline rather
// than outliving a visitor the SSO has since dropped for up to 30 days.
pub const HEADER_SESSION_TTL: Duration = Duration::from_secs(5 * 60);

type ActiveAt = Arc<Mutex<Instant>>;

// ! A bearer password brings no cookie: every script holding it shares one
// session, renewed by each request since each one gives the password again.
// A `mkt_…` token instead gets its own, keyed by the token's own id (already
// public: it is shown in the tokens list and named in revoke requests), so
// revoking one token ends only its sessions, never another token's or the
// shared password session.
#[derive(Clone, PartialEq, Eq)]
enum Holder {
    Cookie([u8; 32]),
    Bearer,
    Header([u8; 32]),
    Token(Arc<str>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HolderKind {
    Session,
    Header,
    Token,
}

fn kind(holder: &Holder) -> HolderKind {
    match holder {
        Holder::Header(_) => HolderKind::Header,
        Holder::Token(_) => HolderKind::Token,
        Holder::Cookie(_) | Holder::Bearer => HolderKind::Session,
    }
}

fn limit_for(kind: HolderKind) -> usize {
    match kind {
        HolderKind::Session => MAX_SESSIONS,
        HolderKind::Header => MAX_HEADER_SESSIONS,
        HolderKind::Token => MAX_TOKEN_SESSIONS,
    }
}

struct Session {
    holder: Holder,
    expires_at: Instant,
    active_at: ActiveAt,
    revoked: CancellationToken,
}

fn read(active_at: &ActiveAt) -> Instant {
    *locked(active_at)
}

impl Session {
    fn new(holder: Holder, now: Instant, expires_at: Instant) -> Self {
        Self {
            holder,
            expires_at,
            active_at: Arc::new(Mutex::new(now)),
            revoked: CancellationToken::new(),
        }
    }

    // ! Only a cookie session is the dashboard's own sign-in that the
    // auto-lock protects: a bearer, header or `mkt_…` token session must
    // outlive the idle limit, or every open SSE/WebSocket stream of a
    // local-API token would be cut at the dashboard's auto-lock, however
    // short it is set.
    fn idle_at(&self, idle_limit: Option<Duration>) -> Option<Instant> {
        idle_limit
            .filter(|_| matches!(self.holder, Holder::Cookie(_)))
            .map(|limit| read(&self.active_at) + limit)
    }

    fn alive_at(&self, now: Instant, idle_limit: Option<Duration>) -> bool {
        now < self.expires_at && self.idle_at(idle_limit).is_none_or(|idle_at| now < idle_at)
    }

    fn lease(&self) -> SessionLease {
        SessionLease {
            revoked: self.revoked.clone(),
            expires_at: self.expires_at,
            active_at: self.active_at.clone(),
            renewable: matches!(self.holder, Holder::Header(_)),
            token_id: match &self.holder {
                Holder::Token(id) => Some(id.clone()),
                Holder::Cookie(_) | Holder::Bearer | Holder::Header(_) => None,
            },
        }
    }
}

#[derive(Clone)]
pub struct SessionLease {
    revoked: CancellationToken,
    expires_at: Instant,
    active_at: ActiveAt,
    // ! A header lease ends on its own short deadline: its close code lets
    // the UI quietly reconnect through the proxy, instead of showing a
    // sign-in screen like a real session end does.
    renewable: bool,
    // ! The `mkt_…` token that opened this session; `None` for the app's own
    // sign-in (password, cookie or trusted header).
    token_id: Option<Arc<str>>,
}

impl SessionLease {
    // ! An open SSE or WebSocket loop selects on this: it resolves the
    // moment the holder's session is revoked (sign-out, token revoke) or
    // reaches its own deadline, whichever comes first, instead of only the
    // TCP connection dropping.
    pub async fn ended(&self) {
        tokio::select! {
            _ = self.revoked.cancelled() => {}
            _ = tokio::time::sleep_until(self.expires_at) => {}
        }
    }

    // ! Only the activity route calls it: what the interface asks on its own (the
    // logs every five seconds, a snapshot) keeps no session open.
    pub fn touch(&self) {
        *locked(&self.active_at) = Instant::now();
    }

    pub fn renewable(&self) -> bool {
        self.renewable
    }

    pub fn token_id(&self) -> Option<&str> {
        self.token_id.as_deref()
    }
}

#[derive(Default)]
pub struct Sessions {
    entries: RwLock<Vec<Session>>,
    created: Notify,
    // ! Every value ever signed in through the header during this process,
    // not tied to any one session: its short TTL would otherwise log the
    // same person again at every renewal.
    logged_header_values: Mutex<Vec<[u8; 32]>>,
}

fn hash(session: &str) -> [u8; 32] {
    Sha256::digest(session.as_bytes()).into()
}

// ! How long is left until a token's own expiry, or `SESSION_MAX_AGE` for a
// token that never expires: a session never outlives the credential that
// opened it, and never outlives a month either way.
fn remaining(expires_at: Option<Timestamp>) -> Duration {
    match expires_at {
        None => SESSION_MAX_AGE,
        Some(at) => {
            Duration::try_from(at.duration_since(Timestamp::now())).unwrap_or(Duration::ZERO)
        }
    }
}

// ! Each kind keeps its own cap (`MAX_SESSIONS` for cookies and the bearer,
// `MAX_HEADER_SESSIONS` for the header, `MAX_TOKEN_SESSIONS` for `mkt_…`
// tokens): flooding one kind evicts only its own oldest entry, never another
// visitor's, script's or token's session.
fn add(
    entries: &mut Vec<Session>,
    holder: Holder,
    now: Instant,
    expires_at: Instant,
) -> SessionLease {
    entries.retain(|entry| {
        let alive = now < entry.expires_at;

        if !alive {
            entry.revoked.cancel();
        }

        alive
    });

    let want = kind(&holder);
    let session = Session::new(holder, now, expires_at);
    let lease = session.lease();

    entries.push(session);

    let of_same_kind = |entry: &Session| kind(&entry.holder) == want;
    let limit = limit_for(want);

    if entries.iter().filter(|entry| of_same_kind(entry)).count() > limit {
        let index = entries
            .iter()
            .position(of_same_kind)
            .expect("just counted at least one");

        entries.remove(index).revoked.cancel();
    }

    lease
}

impl Sessions {
    pub async fn create(&self) -> String {
        let mut raw = [0u8; SESSION_BYTES];
        rand::fill(&mut raw);
        let session = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw);
        let now = Instant::now();

        add(
            &mut *self.entries.write().await,
            Holder::Cookie(hash(&session)),
            now,
            now + SESSION_MAX_AGE,
        );
        self.created.notify_waiters();

        session
    }

    // ! Like a header or `mkt_…` token session, never ended by the auto-lock:
    // only a cookie session is (`Session::idle_at`).
    pub async fn bearer(&self) -> SessionLease {
        let now = Instant::now();
        let mut entries = self.entries.write().await;
        let alive = entries
            .iter()
            .find(|entry| entry.holder == Holder::Bearer && now < entry.expires_at);

        if let Some(entry) = alive {
            *locked(&entry.active_at) = now;

            return entry.lease();
        }

        let lease = add(&mut entries, Holder::Bearer, now, now + SESSION_MAX_AGE);

        drop(entries);
        self.created.notify_waiters();

        lease
    }

    // ! Behind the trusted proxy the header is checked on every request, so
    // nothing here needs revoking by hand: a short, per-value hard deadline
    // (not 30 days) forces the next request through the proxy again, ending
    // a push channel for anyone the SSO has since dropped and never sharing
    // one person's session with another.
    pub async fn header(&self, value: &str) -> SessionLease {
        let now = Instant::now();
        let key = hash(value);
        let mut entries = self.entries.write().await;
        let alive = entries.iter().find(|entry| {
            matches!(&entry.holder, Holder::Header(stored) if *stored == key)
                && now < entry.expires_at
        });

        if let Some(entry) = alive {
            *locked(&entry.active_at) = now;

            return entry.lease();
        }

        // ! Logged once per value for the whole process, not once per
        // session: the short TTL would otherwise renew this line every few
        // minutes for the same person. Its own target, read by neither
        // `/api/logs` nor the "Copy for a bug report" export (they keep only
        // the app's and its core's lines): the value names a real person,
        // not an error to triage.
        self.log_header_value_once(value, key);

        let lease = add(
            &mut entries,
            Holder::Header(key),
            now,
            now + HEADER_SESSION_TTL,
        );

        drop(entries);
        self.created.notify_waiters();

        lease
    }

    // ! One session per `mkt_…` token id, so `revoke_token` (called the
    // moment the token row is deleted) ends only that token's open streams,
    // and so this token's lease dies with the token's own expiry rather than
    // the generic bearer session's 30 days.
    pub async fn token(&self, id: &str, token_expires_at: Option<Timestamp>) -> SessionLease {
        let now = Instant::now();
        let mut entries = self.entries.write().await;
        let alive = entries.iter().find(|entry| {
            matches!(&entry.holder, Holder::Token(stored) if **stored == *id)
                && now < entry.expires_at
        });

        if let Some(entry) = alive {
            *locked(&entry.active_at) = now;

            return entry.lease();
        }

        let expires_at = now + remaining(token_expires_at);
        let lease = add(&mut entries, Holder::Token(id.into()), now, expires_at);

        drop(entries);
        self.created.notify_waiters();

        lease
    }

    fn log_header_value_once(&self, value: &str, key: [u8; 32]) {
        let mut logged = locked(&self.logged_header_values);

        if logged.contains(&key) {
            return;
        }

        if logged.len() >= LOGGED_VALUES_MAX {
            logged.remove(0);
        }

        logged.push(key);
        drop(logged);

        let shown: String = value.chars().take(LOGGED_VALUE_MAX_CHARS).collect();
        tracing::info!(target: "miner_server", user = shown.as_str(), "signed in through the trusted proxy header");
    }

    pub async fn find(&self, session: &str, idle_limit: Option<Duration>) -> Option<SessionLease> {
        let now = Instant::now();
        let wanted = hash(session);

        self.entries
            .read()
            .await
            .iter()
            .find(|entry| match &entry.holder {
                Holder::Cookie(stored) => bool::from(stored.ct_eq(&wanted)),
                Holder::Bearer | Holder::Header(_) | Holder::Token(_) => false,
            })
            .filter(|entry| entry.alive_at(now, idle_limit))
            .map(Session::lease)
    }

    async fn end_idle_at(&self, now: Instant, idle_limit: Option<Duration>) -> Option<Instant> {
        idle_limit?;

        let idle = |entry: &Session| entry.idle_at(idle_limit).is_some_and(|at| at <= now);

        if self.entries.read().await.iter().any(idle) {
            self.entries.write().await.retain(|entry| {
                let ended = idle(entry);

                if ended {
                    entry.revoked.cancel();
                }

                !ended
            });
        }

        self.entries
            .read()
            .await
            .iter()
            .filter_map(|entry| entry.idle_at(idle_limit))
            .min()
    }

    // ! Runs for the server's whole life: ends every cookie session left idle
    // past `idle_limit()` (the app's auto-lock setting, read again whenever
    // `settings_changed` fires) and sleeps until the next one could be.
    pub async fn end_idle<F, Fut>(&self, settings_changed: &Notify, idle_limit: F)
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Option<Duration>>,
    {
        let changed = settings_changed.notified();
        tokio::pin!(changed);
        changed.as_mut().enable();

        let created = self.created.notified();
        tokio::pin!(created);
        created.as_mut().enable();

        loop {
            let next = self.end_idle_at(Instant::now(), idle_limit().await).await;
            let deadline = async {
                match next {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };

            tokio::select! {
                _ = deadline => {}
                _ = &mut changed => {
                    changed.set(settings_changed.notified());
                    changed.as_mut().enable();
                }
                _ = &mut created => {
                    created.set(self.created.notified());
                    created.as_mut().enable();
                }
            }
        }
    }

    // ! Ends a token's open streams the moment the app revokes it anywhere
    // (the HTTP route, the desktop window, the Supervisor discovery remint),
    // without that caller needing a reference to this very `Sessions`. A
    // lagged receiver (this `Sessions` fell far behind) ends every token's
    // session at once: safe, since a kept-alive token session is re-created
    // on its next request regardless.
    pub async fn watch_token_revocations(&self, mut revocations: broadcast::Receiver<String>) {
        loop {
            match revocations.recv().await {
                Ok(id) => self.revoke_token(&id).await,
                Err(RecvError::Lagged(_)) => {
                    self.end(|holder| matches!(holder, Holder::Token(_))).await;
                }
                Err(RecvError::Closed) => return,
            }
        }
    }

    pub async fn revoke(&self, session: &str) {
        let wanted = hash(session);

        self.end(|holder| match holder {
            Holder::Cookie(stored) => bool::from(stored.ct_eq(&wanted)),
            Holder::Bearer | Holder::Header(_) | Holder::Token(_) => false,
        })
        .await;
    }

    pub async fn revoke_bearer(&self) {
        self.end(|holder| matches!(holder, Holder::Bearer)).await;
    }

    // ! Called the moment a `mkt_…` token's row is deleted: ends its open SSE
    // and WebSocket streams instead of letting them outlive the token until
    // the connection happens to drop.
    pub async fn revoke_token(&self, id: &str) {
        self.end(|holder| matches!(holder, Holder::Token(stored) if **stored == *id))
            .await;
    }

    async fn end(&self, ended: impl Fn(&Holder) -> bool) {
        self.entries.write().await.retain(|entry| {
            let kept = !ended(&entry.holder);

            if !kept {
                entry.revoked.cancel();
            }

            kept
        });
    }

    // ! Ends every open session the moment the server starts shutting
    // down, so every SSE and WebSocket loop selecting on `lease.ended()`
    // closes itself at once instead of only on its own deadline or a
    // dropped TCP connection: graceful shutdown then has nothing long-lived
    // left to wait for.
    pub async fn end_all(&self) {
        self.end(|_| true).await;
    }
}
