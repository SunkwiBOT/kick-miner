use std::time::Duration;

use reqwest::Method;
use tokio::sync::RwLock;
use tokio::time::Instant;

use super::http::KickHttp;
use super::KICK_ORIGIN;
use crate::error::{Error, Result};

pub const DEFAULT_INTERVAL: Duration = Duration::from_secs(120);
const MIN_INTERVAL: Duration = Duration::from_secs(30);
const MAX_INTERVAL: Duration = Duration::from_secs(300);
pub const CACHE_TTL: Duration = Duration::from_secs(600);

pub fn clamp_interval(seconds: u64) -> Duration {
    Duration::from_secs(seconds.clamp(MIN_INTERVAL.as_secs(), MAX_INTERVAL.as_secs()))
}

// ! Undocumented, read by Kick's own web client; Kick answers `120` seconds.
pub async fn fetch_watch_interval(http: &KickHttp) -> Result<Duration> {
    let address = format!("{KICK_ORIGIN}/api/internal/settings/global");
    let body = http
        .send(
            Method::GET,
            &address,
            None,
            None,
            false,
            crate::requests::RequestKind::Api,
            None,
        )
        .await?;

    parse_watch_interval(&body)
}

fn parse_watch_interval(body: &serde_json::Value) -> Result<Duration> {
    let seconds = body["events"]["tracking.user.watch.livestream"]["interval"]
        .as_u64()
        .ok_or_else(|| Error::InvalidResponse("watch interval missing".into()))?;

    Ok(clamp_interval(seconds))
}

// ! Cached 10 minutes client-side: a failed refresh keeps serving the last
// known value (or the documented default) rather than poisoning the cache
// with an error, so the next call tries again instead of being stuck.
pub struct WatchIntervalCache {
    state: RwLock<Option<(Instant, Duration)>>,
}

impl WatchIntervalCache {
    pub fn new() -> Self {
        Self {
            state: RwLock::new(None),
        }
    }

    pub async fn get(&self, http: &KickHttp) -> Duration {
        if let Some((fetched_at, interval)) = *self.state.read().await {
            if fetched_at.elapsed() < CACHE_TTL {
                return interval;
            }
        }

        match fetch_watch_interval(http).await {
            Ok(interval) => {
                *self.state.write().await = Some((Instant::now(), interval));

                interval
            }
            Err(error) => {
                tracing::debug!(%error, "watch interval not refreshed, keeping the last known value");

                self.state
                    .read()
                    .await
                    .map_or(DEFAULT_INTERVAL, |(_, interval)| interval)
            }
        }
    }
}

impl Default for WatchIntervalCache {
    fn default() -> Self {
        Self::new()
    }
}
