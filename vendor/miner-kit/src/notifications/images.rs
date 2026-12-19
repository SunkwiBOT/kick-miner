// ! Only pictures on the platform's CDN are fetched, so an event never makes
// the app download an arbitrary URL.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use reqwest::header::CONTENT_TYPE;
use sha2::{Digest, Sha256};
use tokio::time::Instant;
use url::Url;

use super::{Brand, Error, Result};
use crate::http::{read_bounded, trusted_host, ReadError};
use crate::requests::{url_target, RequestKind, RequestLog};
use crate::server::access::HTTPS;
use crate::sync::locked;
use crate::App;

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const PRUNE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_REDIRECTS: usize = 3;
const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

pub(crate) fn on_cdn(brand: &Brand, url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| trusted(brand.cdn_hosts, &url))
}

fn trusted(hosts: &[&str], url: &Url) -> bool {
    trusted_host(url, HTTPS, hosts)
}

pub struct ImageCache<K: RequestKind> {
    dir: PathBuf,
    client: reqwest::Client,
    requests: RequestLog<K>,
    kind: K,
    brand: &'static Brand,
    pruned_at: Arc<Mutex<Instant>>,
}

impl<K: RequestKind> Clone for ImageCache<K> {
    fn clone(&self) -> Self {
        Self {
            dir: self.dir.clone(),
            client: self.client.clone(),
            requests: self.requests.clone(),
            kind: self.kind,
            brand: self.brand,
            pruned_at: self.pruned_at.clone(),
        }
    }
}

impl<K: RequestKind> ImageCache<K> {
    pub async fn open(
        data_dir: &Path,
        app: &App,
        brand: &'static Brand,
        requests: RequestLog<K>,
        kind: K,
    ) -> Result<Self> {
        let dir = data_dir.join("cache").join("images");

        tokio::fs::create_dir_all(&dir).await.map_err(disk)?;

        let hosts = brand.cdn_hosts;
        let redirects = reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() < MAX_REDIRECTS && trusted(hosts, attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(redirects)
            .user_agent(app.user_agent.as_str())
            .build()
            .map_err(network)?;
        let cache = Self {
            dir,
            client,
            requests,
            kind,
            brand,
            pruned_at: Arc::new(Mutex::new(Instant::now())),
        };

        cache.prune(MAX_AGE).await;

        Ok(cache)
    }

    pub async fn fetch(&self, url: &str) -> Result<PathBuf> {
        self.prune_daily().await;

        let url = Url::parse(url)
            .ok()
            .filter(|url| trusted(self.brand.cdn_hosts, url))
            .ok_or_else(|| {
                Error::failed(format!("picture is not on {}'s CDN", self.brand.platform))
            })?;
        let path = self.path_for(&url);

        if tokio::fs::try_exists(&path).await.unwrap_or(false) {
            return Ok(path);
        }

        let bytes = self.download(url).await?;

        store(&path, &bytes).await?;

        Ok(path)
    }

    fn path_for(&self, url: &Url) -> PathBuf {
        let hash = hex::encode(Sha256::digest(url.as_str().as_bytes()));

        self.dir.join(format!("{hash}.{}", extension(url)))
    }

    async fn prune_daily(&self) {
        let due = {
            let mut pruned_at = locked(&self.pruned_at);
            let due = pruned_at.elapsed() >= PRUNE_EVERY;

            if due {
                *pruned_at = Instant::now();
            }

            due
        };

        if due {
            self.prune(MAX_AGE).await;
        }
    }

    async fn download(&self, url: Url) -> Result<Vec<u8>> {
        let pending = self
            .requests
            .start(self.kind, url_target(&url))
            .method(&reqwest::Method::GET);
        let sent = self.client.get(url).send().await;

        pending.sent(&sent);

        let response = sent.map_err(network)?;

        if !response.status().is_success() {
            return Err(Error::failed(format!(
                "picture answered {}",
                response.status().as_u16()
            )));
        }

        let image = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("image/"));

        if !image {
            return Err(Error::failed("picture is not an image"));
        }

        read_bounded(response, MAX_BYTES)
            .await
            .map_err(|error| match error {
                ReadError::TooLarge => too_large(),
                ReadError::Transport(error) => network(error),
            })
    }

    async fn prune(&self, max_age: Duration) {
        let Ok(mut entries) = tokio::fs::read_dir(&self.dir).await else {
            return;
        };
        let now = SystemTime::now();

        while let Ok(Some(entry)) = entries.next_entry().await {
            let expired = entry
                .metadata()
                .await
                .ok()
                .filter(|metadata| metadata.is_file())
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| now.duration_since(modified).ok())
                .is_some_and(|age| age > max_age);

            if expired {
                let _ = tokio::fs::remove_file(entry.path()).await;
            }
        }
    }
}

fn extension(url: &Url) -> &'static str {
    let name = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .unwrap_or_default();
    let found = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    EXTENSIONS
        .into_iter()
        .find(|known| found.as_deref() == Some(*known))
        .unwrap_or("img")
}

async fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let partial = path.with_extension(format!("{}.part", crate::ids::random_hex(4)));

    tokio::fs::write(&partial, bytes).await.map_err(disk)?;

    if let Err(error) = tokio::fs::rename(&partial, path).await {
        let _ = tokio::fs::remove_file(&partial).await;

        return Err(disk(error));
    }

    Ok(())
}

fn too_large() -> Error {
    Error::failed(format!("picture is larger than {MAX_BYTES} bytes"))
}

fn network(error: reqwest::Error) -> Error {
    Error::failed(format!("picture download failed: {}", Error::from(error)))
}

fn disk(error: std::io::Error) -> Error {
    Error::failed(format!("picture cache: {error}"))
}
