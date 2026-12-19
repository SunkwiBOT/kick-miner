// ! The account's picture lives on the product site (`/avatars/<seed>.svg`),
// a host the app's `img-src` does not list: it is fetched here and handed to
// the page as a `data:` address, which it does.

use std::time::Duration;

use base64::Engine;
use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;
use url::Url;

use crate::http::{read_bounded, trusted_host};
use crate::server::access::HTTPS;

// ! An `<img>` never runs an SVG's scripts nor loads what it links.
const TYPES: &[&str] = &[
    "image/svg+xml",
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
];
const MAX_BYTES: usize = 512 * 1024;
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REDIRECTS: usize = 3;

fn trusted(url: &Url, site_host: &str) -> bool {
    trusted_host(url, HTTPS, &[site_host])
}

pub(super) fn accepted(address: &str, site: &Url) -> Option<Url> {
    let site_host = site.host_str()?;

    Url::parse(address)
        .ok()
        .filter(|url| trusted(url, site_host))
}

pub(super) fn data_url(content_type: &str, bytes: &[u8]) -> Option<String> {
    let media = content_type.split(';').next()?.trim().to_ascii_lowercase();

    TYPES.contains(&media.as_str()).then(|| {
        format!(
            "data:{media};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )
    })
}

// ! `None` for a picture this app does not fetch, or one that did not come:
// the page then shows the initials.
pub(super) async fn fetch(
    address: &str,
    site: &Url,
    user_agent: &str,
    route: &crate::http::Route,
) -> Option<String> {
    let url = accepted(address, site)?;
    let site_host = site.host_str()?.to_owned();
    let client = reqwest::Client::builder()
        .user_agent(user_agent)
        .timeout(TIMEOUT)
        .redirect(Policy::custom(move |attempt| {
            if attempt.previous().len() < MAX_REDIRECTS && trusted(attempt.url(), &site_host) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }));

    let client = route.client(client)?;
    let answer = async {
        let response = client.build().ok()?.get(url).send().await.ok()?;

        if !response.status().is_success() {
            return None;
        }

        let content_type = response
            .headers()
            .get(CONTENT_TYPE)?
            .to_str()
            .ok()?
            .to_owned();
        let bytes = read_bounded(response, MAX_BYTES).await.ok()?;

        data_url(&content_type, &bytes)
    }
    .await;

    if answer.is_none() {
        tracing::debug!("the account profile picture was not fetched");
    }

    answer
}
