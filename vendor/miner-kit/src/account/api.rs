use std::sync::{PoisonError, RwLock};
use std::time::Duration;

use bytes::Bytes;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE, RETRY_AFTER};
use reqwest::{Method, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use url::Url;

use super::tokens::AccessToken;
use super::{Config, Error, Route, REQUEST_TIMEOUT};

const INSTALL_ID_HEADER: &str = "x-install-id";

#[derive(Debug)]
pub(crate) struct OAuthRefusal {
    pub(crate) code: String,
    pub(crate) description: Option<String>,
}

impl From<OAuthRefusal> for Error {
    fn from(refusal: OAuthRefusal) -> Self {
        Self::OAuth {
            code: refusal.code,
            description: refusal.description,
        }
    }
}

#[derive(Deserialize)]
struct OAuthErrorBody {
    error: String,
    error_description: Option<String>,
}

pub(crate) struct Api {
    // ! Replaced whole when the app's account proxy changes; a
    // request already sent keeps the client it started with. `None` while
    // the route is blocked.
    http: RwLock<Option<reqwest::Client>>,
    config: Config,
}

impl Api {
    pub(crate) fn new(config: Config) -> Result<Self, Error> {
        if config.base_url.cannot_be_a_base() {
            return Err(Error::InvalidConfig("the base URL cannot hold a path"));
        }

        let http = client(&config, &config.route)?;

        Ok(Self {
            http: RwLock::new(http),
            config,
        })
    }

    pub(crate) fn set_route(&self, route: &Route) -> Result<(), Error> {
        let http = client(&self.config, route)?;

        *self.http.write().unwrap_or_else(PoisonError::into_inner) = http;

        Ok(())
    }

    fn http(&self) -> Result<reqwest::Client, Error> {
        self.http
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .ok_or(Error::ProxyUnusable)
    }

    pub(crate) fn client_id(&self) -> &str {
        &self.config.client_id
    }

    // ! `new` refused a base URL that cannot hold a path.
    fn endpoint(&self, path: &str) -> Url {
        let mut url = self.config.base_url.clone();

        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().extend(path.split('/'));
        }

        url
    }

    pub(crate) async fn oauth<T: DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<Result<T, OAuthRefusal>, Error> {
        let response = self
            .http()?
            .post(self.endpoint(path))
            .form(form)
            .send()
            .await
            .map_err(Error::Transport)?;
        let status = response.status();

        if status.is_success() {
            return read_json(response).await.map(Ok);
        }

        if status == StatusCode::BAD_REQUEST || status == StatusCode::UNAUTHORIZED {
            let body = response.bytes().await.map_err(Error::Transport)?;

            if let Ok(refusal) = serde_json::from_slice::<OAuthErrorBody>(&body) {
                return Ok(Err(OAuthRefusal {
                    code: refusal.error,
                    description: refusal.error_description,
                }));
            }

            return Err(Error::Status {
                status: status.as_u16(),
            });
        }

        Err(status_error(&response))
    }

    pub(crate) async fn oauth_empty(&self, path: &str, form: &[(&str, &str)]) -> Result<(), Error> {
        let response = self
            .http()?
            .post(self.endpoint(path))
            .form(form)
            .send()
            .await
            .map_err(Error::Transport)?;

        if response.status().is_success() {
            return Ok(());
        }

        Err(status_error(&response))
    }

    pub(crate) async fn bearer(
        &self,
        method: Method,
        path: &str,
        token: &AccessToken,
        body: Option<Bytes>,
    ) -> Result<Response, Error> {
        let mut request = self
            .http()?
            .request(method, self.endpoint(path))
            .bearer_auth(token.expose());

        if let Some(body) = body {
            request = request.header(CONTENT_TYPE, "application/json").body(body);
        }

        request.send().await.map_err(Error::Transport)
    }
}

fn client(config: &Config, route: &Route) -> Result<Option<reqwest::Client>, Error> {
    let install_id = HeaderValue::from_str(&config.install_id)
        .map_err(|_| Error::InvalidConfig("request header"))?;
    let mut headers = HeaderMap::new();

    headers.insert(INSTALL_ID_HEADER, install_id);

    let builder = reqwest::Client::builder()
        .user_agent(&config.user_agent)
        .default_headers(headers)
        .timeout(REQUEST_TIMEOUT)
        // ! A 307/308 would replay a form body holding the refresh token
        // or the device code to wherever it points.
        .redirect(reqwest::redirect::Policy::none());

    route
        .client(builder)
        .map(|builder| {
            builder
                .build()
                .map_err(|_| Error::InvalidConfig("user agent"))
        })
        .transpose()
}

pub(crate) async fn read_json<T: DeserializeOwned>(response: Response) -> Result<T, Error> {
    let body = response.bytes().await.map_err(Error::Transport)?;

    // ! Only the position: serde's message quotes the offending value, which
    // may be a token.
    serde_json::from_slice(&body).map_err(|error| {
        Error::InvalidResponse(format!(
            "{:?} error at line {} column {}",
            error.classify(),
            error.line(),
            error.column()
        ))
    })
}

pub(crate) fn status_error(response: &Response) -> Error {
    let status = response.status();

    match status {
        StatusCode::TOO_MANY_REQUESTS => Error::RateLimited {
            retry_after: response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse().ok())
                .map(Duration::from_secs),
        },
        // ! Any 5xx, Cloudflare's 52x and 530 included: the site is down or
        // failing, not refusing this request.
        _ if status.is_server_error() => Error::Unavailable {
            status: status.as_u16(),
        },
        _ => Error::Status {
            status: status.as_u16(),
        },
    }
}
