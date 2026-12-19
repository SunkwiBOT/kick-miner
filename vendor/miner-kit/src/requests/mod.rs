mod log;
mod pending;
pub mod sqlite;
mod targets;

pub use log::RequestLog;
pub use pending::{Failure, Pending, RequestFailure};
pub use targets::{address_target, host_target, url_target};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

pub const LIVE_CAPACITY: usize = 1000;
pub const BUCKET_MINUTES: i64 = 10;
pub const REPORT_MAX: usize = 4000;

// ! The app's own request kinds (its platform's endpoints plus the ones
// the kit records): a fieldless enum, written in capitals.
pub trait RequestKind:
    Copy + Eq + std::hash::Hash + std::fmt::Debug + Send + Sync + 'static
{
    const ALL: &'static [Self];

    fn as_str(self) -> &'static str;

    // ! Recorded in its bucket's group whatever its outcome, never as a row
    // of its own: requests too frequent to list one by one.
    fn always_grouped(self) -> bool {
        false
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequestOutcome {
    Ok,
    Status,
    Timeout,
    Connect,
    Network,
    Graphql,
    Closed,
}

impl RequestOutcome {
    pub const ALL: [Self; 7] = [
        Self::Ok,
        Self::Status,
        Self::Timeout,
        Self::Connect,
        Self::Network,
        Self::Graphql,
        Self::Closed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Status => "STATUS",
            Self::Timeout => "TIMEOUT",
            Self::Connect => "CONNECT",
            Self::Network => "NETWORK",
            Self::Graphql => "GRAPHQL",
            Self::Closed => "CLOSED",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|outcome| outcome.as_str() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SocketEvent {
    Connect,
    Reconnect,
    Close,
}

impl SocketEvent {
    pub const ALL: [Self; 3] = [Self::Connect, Self::Reconnect, Self::Close];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "CONNECT",
            Self::Reconnect => "RECONNECT",
            Self::Close => "CLOSE",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|event| event.as_str() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequestSource {
    Live,
    Stored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "RequestGroupType"))]
pub struct RequestGroup {
    pub count: u32,
    pub max_ms: u64,
    pub until: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "RequestEntryType"))]
pub struct RequestEntry<K> {
    pub id: u64,
    pub source: RequestSource,
    pub at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub account_id: Option<String>,
    pub kind: K,
    // ! The HTTP method (`GET`, `POST`…), first on its Journal line; none for a socket's event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub method: Option<String>,
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub socket: Option<SocketEvent>,
    pub outcome: RequestOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub status: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub detail: Option<String>,
    pub duration_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub group: Option<RequestGroup>,
}

impl<K: RequestKind> RequestEntry<K> {
    pub fn failed(&self) -> bool {
        self.outcome != RequestOutcome::Ok
    }

    pub fn report_line(&self, login: Option<&str>, zone: &jiff::tz::TimeZone) -> String {
        let mut line = format!("{} ", crate::tz::format_local(self.at, zone));

        if let Some(login) = login {
            line.push_str(&format!("[{login}] "));
        }

        // ! As the Journal draws it: the method, the status, the time taken, then the rest.
        if let Some(method) = &self.method {
            line.push_str(&format!("{method} "));
        }

        if let Some(status) = self.status {
            line.push_str(&format!("{status} "));
        }

        line.push_str(&format!("{} ms ", self.duration_ms));
        line.push_str(self.kind.as_str());

        if !self.target.is_empty() {
            line.push_str(&format!(" {}", self.target));
        }

        if let Some(socket) = self.socket {
            line.push_str(&format!(" {}", socket.as_str()));
        }

        if self.failed() {
            line.push_str(&format!(" {}", self.outcome.as_str()));
        }

        if let Some(detail) = &self.detail {
            line.push_str(&format!(" ({detail})"));
        }

        if let Some(group) = &self.group {
            line.push_str(&format!(
                " ×{} until {}, max {} ms",
                group.count,
                group.until.to_zoned(zone.clone()).strftime("%H:%M"),
                group.max_ms
            ));
        }

        line
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RequestFilter<'a, K> {
    pub account_ids: Option<&'a [String]>,
    pub kinds: Option<&'a [K]>,
    pub errors_only: bool,
}

impl<K> Default for RequestFilter<'_, K> {
    fn default() -> Self {
        Self {
            account_ids: None,
            kinds: None,
            errors_only: false,
        }
    }
}

impl<K: RequestKind> RequestFilter<'_, K> {
    pub fn keeps(&self, entry: &RequestEntry<K>) -> bool {
        self.account_ids.is_none_or(|accounts| {
            entry
                .account_id
                .as_deref()
                .is_some_and(|account| accounts.iter().any(|id| id == account))
        }) && self.kinds.is_none_or(|kinds| kinds.contains(&entry.kind))
            && (!self.errors_only || entry.failed())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestCursor {
    pub live_id: Option<u64>,
    pub stored_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPage<K> {
    pub requests: Vec<RequestEntry<K>>,
    pub next: RequestCursor,
}

impl<K> Default for RequestPage<K> {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            next: RequestCursor::default(),
        }
    }
}

// ! No `DurationRound`-equivalent in jiff for a plain `Timestamp`: bucketing to a
// whole number of minutes since the epoch is exact with `div_euclid`, which also
// matches (rather than panics on) a timestamp before 1970.
pub fn bucket_of(at: Timestamp) -> Timestamp {
    let bucket_seconds = BUCKET_MINUTES * 60;
    let second = at.as_second().div_euclid(bucket_seconds) * bucket_seconds;

    Timestamp::from_second(second).unwrap_or(at)
}

pub fn bucket_end(start: Timestamp) -> Timestamp {
    start + SignedDuration::from_mins(BUCKET_MINUTES)
}
