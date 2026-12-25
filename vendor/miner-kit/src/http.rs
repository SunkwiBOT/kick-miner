use url::Url;

pub mod limiter;
pub mod reach;
pub use limiter::{limiter_for, EgressLimiter, Paused};
pub use reach::Reach;

// ! Where the requests to the app's product site go (sign-in, stats, live
// status, catalogue, badges, the account's picture): direct, through the
// user's proxy, or nowhere while a proxy is set but cannot be read or used.
// Blocked, nothing leaves: never straight from this address in its place.
#[derive(Debug, Clone, Default)]
pub enum Route {
    #[default]
    Direct,
    Proxy(Box<reqwest::Proxy>),
    Blocked,
}

impl Route {
    pub fn proxy(proxy: reqwest::Proxy) -> Self {
        Self::Proxy(Box::new(proxy))
    }

    // ! `None` when blocked: no client exists to send anything.
    pub fn client(&self, builder: reqwest::ClientBuilder) -> Option<reqwest::ClientBuilder> {
        match self {
            Self::Direct => Some(builder),
            Self::Proxy(proxy) => Some(builder.proxy((**proxy).clone())),
            Self::Blocked => None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("answer too large")]
    TooLarge,
    #[error(transparent)]
    Transport(#[from] reqwest::Error),
}

// ! A compressed body is unpacked while it streams, so the bound also holds
// for a small download that unpacks into a huge one.
pub async fn read_bounded(
    mut response: reqwest::Response,
    max: usize,
) -> Result<Vec<u8>, ReadError> {
    if response
        .content_length()
        .is_some_and(|length| length > max as u64)
    {
        return Err(ReadError::TooLarge);
    }

    let mut body = Vec::new();

    while let Some(chunk) = response.chunk().await? {
        if body.len() + chunk.len() > max {
            return Err(ReadError::TooLarge);
        }

        body.extend_from_slice(&chunk);
    }

    Ok(body)
}

// ! The scheme given, no credentials, the default port, and a host that is
// one of the suffixes or a subdomain of one (`evil-example.com` is not under
// `example.com`).
pub fn trusted_host(url: &Url, scheme: &str, suffixes: &[&str]) -> bool {
    url.scheme() == scheme
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.host_str().is_some_and(|host| {
            suffixes.iter().any(|suffix| {
                host.strip_suffix(suffix)
                    .is_some_and(|start| start.is_empty() || start.ends_with('.'))
            })
        })
}
