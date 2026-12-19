// ! Never through an account's proxy: a proxy of the environment
// (`HTTPS_PROXY`) applies, as it does to the desktop updater.

use std::time::{Duration, Instant};

use reqwest::redirect::Policy;
use reqwest::Url;
use semver::Version;
use serde::Deserialize;
use tokio::sync::Mutex;

use super::{latest_release_url, releases_api_url, AvailableUpdate, ReleaseNotes, UpdateSchedule};
use crate::requests::{address_target, RequestKind, RequestLog};
use crate::server::access::HTTPS;
use crate::App;

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_BYTES: usize = 256 * 1024;
const ANSWER_FRESH_FOR: Duration = Duration::from_secs(60);
// ! The latest release's file is served by the tagged release, which sends
// it on to GitHub's file storage: nothing else is followed.
const MAX_REDIRECTS: usize = 5;
const GITHUB_HOST: &str = "github.com";
const GITHUB_FILES_HOST_SUFFIX: &str = ".githubusercontent.com";

#[derive(Deserialize)]
struct LatestRelease {
    version: String,
    #[serde(default)]
    notes: Option<String>,
}

// ! No answer from GitHub, or not one this app can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the update check got no usable answer")]
pub struct Unreachable;

// ! The app a server checks for updates for: its request journal, and where
// a found version is told.
pub trait UpdateHost<K: RequestKind>: UpdateSchedule + Sync {
    fn requests(&self) -> &RequestLog<K>;

    fn update_checked(&self);

    fn announce_update(&self, update: &AvailableUpdate);

    fn clear_update(&self);
}

struct Answer {
    asked_at: Instant,
    newer: Result<Option<AvailableUpdate>, Unreachable>,
}

pub struct Releases<K> {
    client: reqwest::Client,
    url: String,
    installed: &'static str,
    kind: K,
    notes: ReleaseNotes<K>,
    last_answer: Mutex<Option<Answer>>,
}

impl<K: RequestKind> Releases<K> {
    pub fn new(app: &App, kind: K) -> reqwest::Result<Self> {
        Self::with_urls(
            app.repository_url,
            &releases_api_url(app.repository_url),
            app,
            kind,
        )
    }

    // ! `repository_url`: the latest release's manifest is read under it.
    pub fn with_urls(
        repository_url: &str,
        notes_url: &str,
        app: &App,
        kind: K,
    ) -> reqwest::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent(app.user_agent.as_str())
            .timeout(TIMEOUT)
            .redirect(Policy::custom(|attempt| {
                if attempt.previous().len() >= MAX_REDIRECTS {
                    attempt.error("too many redirects")
                } else if is_github(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()?;

        Ok(Self {
            client,
            url: latest_release_url(repository_url),
            installed: app.version,
            kind,
            notes: ReleaseNotes::with_url(notes_url, app, kind)?,
            last_answer: Mutex::new(None),
        })
    }

    pub async fn check(
        &self,
        host: &impl UpdateHost<K>,
    ) -> Result<Option<AvailableUpdate>, Unreachable> {
        self.check_at(host, Instant::now()).await
    }

    // ! One answer serves every caller for a minute: a dashboard and a Home
    // Assistant integration asking together cost GitHub one request.
    pub async fn check_at(
        &self,
        host: &impl UpdateHost<K>,
        now: Instant,
    ) -> Result<Option<AvailableUpdate>, Unreachable> {
        let mut last_answer = self.last_answer.lock().await;

        if let Some(answer) = last_answer
            .as_ref()
            .filter(|answer| now.saturating_duration_since(answer.asked_at) < ANSWER_FRESH_FOR)
        {
            return answer.newer.clone();
        }

        let newer = match self.latest(host.requests()).await {
            Ok((latest, notes)) => {
                host.update_checked();

                let newer = if is_newer(&latest, self.installed) {
                    let version = latest.to_string();

                    Some(
                        self.notes
                            .describe(host.requests(), &version, notes.as_deref())
                            .await,
                    )
                } else {
                    None
                };

                match &newer {
                    Some(update) => host.announce_update(update),
                    None => host.clear_update(),
                }

                Ok(newer)
            }
            Err(error) => {
                tracing::info!("the update check failed: {error}");

                Err(Unreachable)
            }
        };

        *last_answer = Some(Answer {
            asked_at: now,
            newer: newer.clone(),
        });

        newer
    }

    pub async fn check_regularly(&self, host: &impl UpdateHost<K>) {
        super::on_schedule(host, || async move { self.check(host).await.is_ok() }).await;
    }

    async fn latest(&self, requests: &RequestLog<K>) -> Result<(Version, Option<String>), String> {
        let pending = requests
            .start(self.kind, address_target(&self.url))
            .method(&reqwest::Method::GET);
        let sent = self
            .client
            .get(&self.url)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await;

        pending.sent(&sent);

        let mut response = sent.map_err(|error| error.without_url().to_string())?;

        let status = response.status();

        if !status.is_success() {
            return Err(format!("GitHub answered {status}"));
        }

        if response
            .content_length()
            .is_some_and(|length| length > MAX_BYTES as u64)
        {
            return Err("the release manifest is too large".to_owned());
        }

        let mut body = Vec::new();

        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| error.without_url().to_string())?
        {
            body.extend_from_slice(&chunk);

            if body.len() > MAX_BYTES {
                return Err("the release manifest is too large".to_owned());
            }
        }

        let release: LatestRelease =
            serde_json::from_slice(&body).map_err(|error| error.to_string())?;
        let version = release.version.trim();
        let parsed = Version::parse(version.strip_prefix('v').unwrap_or(version))
            .map_err(|error| format!("the release version {version:?} is not one: {error}"))?;

        Ok((parsed, release.notes))
    }
}

fn is_github(url: &Url) -> bool {
    url.scheme() == HTTPS
        && url
            .host_str()
            .is_some_and(|host| host == GITHUB_HOST || host.ends_with(GITHUB_FILES_HOST_SUFFIX))
}

fn is_newer(latest: &Version, installed: &str) -> bool {
    Version::parse(installed).is_ok_and(|current| *latest > current)
}
