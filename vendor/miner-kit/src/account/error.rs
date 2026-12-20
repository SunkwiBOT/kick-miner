use std::time::Duration;

use super::stats::QueueError;
use super::status::SourceError;
use super::tokens::StoreError;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid client configuration: {0}")]
    InvalidConfig(&'static str),
    #[error("the product API could not be reached")]
    Transport(#[source] reqwest::Error),
    // ! The account proxy is set but cannot be read or used: nothing went out.
    #[error("the account proxy is set but cannot be used")]
    ProxyUnusable,
    #[error("the product API is unavailable (HTTP {status})")]
    Unavailable { status: u16 },
    #[error("not signed in to the account")]
    SignedOut,
    #[error("the account sign-in was revoked or expired")]
    Revoked,
    #[error("the account sign-in was denied")]
    AccessDenied,
    #[error("the account sign-in code expired")]
    DeviceCodeExpired,
    #[error("cancelled")]
    Cancelled,
    #[error("the product API refused the request: {code}")]
    OAuth {
        code: String,
        description: Option<String>,
    },
    #[error("the product API answered HTTP {status}")]
    Status { status: u16 },
    #[error("too many requests to the product API")]
    RateLimited { retry_after: Option<Duration> },
    #[error("unexpected answer from the product API: {0}")]
    InvalidResponse(String),
    #[error("invalid stats entry: {field}")]
    InvalidStatsEntry { field: &'static str },
    #[error("the token store failed")]
    TokenStore(#[source] StoreError),
    #[error("the stats queue failed")]
    StatsQueue(#[source] QueueError),
    #[error("the product API refused a stats batch twice as invalid: its {hours} hours and {claims} claims are dropped")]
    StatsBatchDropped {
        hours: usize,
        claims: usize,
        more_pending: bool,
    },
    #[error("the app's accounts could not be read")]
    Accounts(#[source] SourceError),
    #[error("the app is locked")]
    Locked,
    #[error("already signed in to the account")]
    AlreadySignedIn,
}

// ! A server's `Retry-After`, kept within what the calling loop allows: `0`
// would resend as fast as the server answers, a huge value would park the
// loop for days.
pub(crate) fn retry_after_within(
    retry_after: Option<Duration>,
    floor: Duration,
    ceiling: Duration,
    otherwise: Duration,
) -> Duration {
    retry_after.map_or(otherwise, |after| after.clamp(floor, ceiling))
}

impl Error {
    // ! A blocked route counts as out of reach: what waits to be sent is
    // kept, and goes once the proxy is usable again.
    pub fn is_unreachable(&self) -> bool {
        matches!(
            self,
            Self::Transport(_) | Self::Unavailable { .. } | Self::ProxyUnusable
        )
    }
}
