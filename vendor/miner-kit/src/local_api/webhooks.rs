// ! Deliveries follow the Standard Webhooks signature scheme
// (https://www.standardwebhooks.com), so receivers can verify them with any
// of its libraries.

use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use jiff::Timestamp;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use serde::Serialize;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use tokio_util::sync::CancellationToken;
use url::{Host, Url};
use zeroize::Zeroizing;

use super::is_public_ip;
use crate::Secret;

pub const ID_HEADER: &str = "webhook-id";
pub const TIMESTAMP_HEADER: &str = "webhook-timestamp";
pub const SIGNATURE_HEADER: &str = "webhook-signature";
pub const SECRET_PREFIX: &str = "whsec_";
pub const SIGNATURE_TOLERANCE: Duration = Duration::from_secs(5 * 60);
pub const DELIVERY_TIMEOUT: Duration = Duration::from_secs(10);

const SECRET_BYTES: usize = 32;
const MESSAGE_ID_BYTES: usize = 16;
const SIGNATURE_VERSION: &str = "v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SecretError {
    #[error("a webhook secret starts with {SECRET_PREFIX}")]
    MissingPrefix,
    #[error("a webhook secret is base64 after its prefix")]
    InvalidEncoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    #[error("missing or invalid webhook timestamp")]
    InvalidTimestamp,
    #[error("the webhook timestamp is outside the tolerance window")]
    Stale,
    #[error("no webhook signature matches")]
    Mismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TargetError {
    #[error("not a valid address")]
    Invalid,
    #[error("webhooks use http or https")]
    UnsupportedScheme,
    #[error("the address is private, loopback or link-local")]
    PrivateAddress,
}

#[derive(Debug, thiserror::Error)]
pub enum WebhookError {
    #[error("webhook address refused: {0}")]
    Target(#[from] TargetError),
    #[error("the webhook receiver refused the delivery (HTTP {status})")]
    Rejected { status: u16 },
    #[error("the webhook delivery failed after {attempts} attempts")]
    Exhausted {
        attempts: u32,
        last_status: Option<u16>,
    },
    #[error("cancelled")]
    Cancelled,
    #[error("invalid webhook client configuration")]
    Client(#[source] reqwest::Error),
    #[error("the event data could not be encoded")]
    Encode(#[source] serde_json::Error),
}

#[derive(Clone)]
pub struct WebhookSecret(Zeroizing<Vec<u8>>);

impl WebhookSecret {
    pub fn generate() -> Self {
        let mut key = Zeroizing::new(vec![0; SECRET_BYTES]);

        rand::fill(&mut key[..]);

        Self(key)
    }

    pub fn parse(value: &str) -> Result<Self, SecretError> {
        let encoded = value
            .strip_prefix(SECRET_PREFIX)
            .ok_or(SecretError::MissingPrefix)?;
        let key = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|_| SecretError::InvalidEncoding)?;

        if key.is_empty() {
            return Err(SecretError::InvalidEncoding);
        }

        Ok(Self(Zeroizing::new(key)))
    }

    pub fn to_secret(&self) -> Secret {
        let mut value = String::from(SECRET_PREFIX);

        base64::engine::general_purpose::STANDARD.encode_string(&self.0[..], &mut value);

        Secret::new(value)
    }

    pub fn sign(&self, message_id: &str, timestamp: i64, body: &[u8]) -> String {
        let mut signature = String::from(SIGNATURE_VERSION);

        signature.push(',');
        base64::engine::general_purpose::STANDARD
            .encode_string(self.mac(message_id, timestamp, body), &mut signature);

        signature
    }

    pub fn verify(
        &self,
        message_id: &str,
        timestamp: &str,
        signatures: &str,
        body: &[u8],
        now: Timestamp,
    ) -> Result<(), SignatureError> {
        let timestamp: i64 = timestamp
            .trim()
            .parse()
            .map_err(|_| SignatureError::InvalidTimestamp)?;

        if now.as_second().abs_diff(timestamp) > SIGNATURE_TOLERANCE.as_secs() {
            return Err(SignatureError::Stale);
        }

        let expected = self.mac(message_id, timestamp, body);
        let matches = signatures
            .split_whitespace()
            .filter_map(|entry| entry.strip_prefix(SIGNATURE_VERSION)?.strip_prefix(','))
            .filter_map(|encoded| {
                base64::engine::general_purpose::STANDARD
                    .decode(encoded)
                    .ok()
            })
            .any(|given| bool::from(given.ct_eq(&expected)));

        if matches {
            Ok(())
        } else {
            Err(SignatureError::Mismatch)
        }
    }

    fn mac(&self, message_id: &str, timestamp: i64, body: &[u8]) -> [u8; 32] {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.0).expect("HMAC accepts a key of any length");

        mac.update(message_id.as_bytes());
        mac.update(b".");
        mac.update(timestamp.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);

        mac.finalize().into_bytes().into()
    }
}

impl fmt::Debug for WebhookSecret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("WebhookSecret([redacted])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookTarget {
    url: Url,
    allow_private: bool,
}

impl WebhookTarget {
    pub fn new(url: &str, allow_private: bool) -> Result<Self, TargetError> {
        let url = Url::parse(url).map_err(|_| TargetError::Invalid)?;

        if !matches!(url.scheme(), "http" | "https") {
            return Err(TargetError::UnsupportedScheme);
        }

        let literal = match url.host() {
            None => return Err(TargetError::Invalid),
            Some(Host::Domain(_)) => None,
            Some(Host::Ipv4(ip)) => Some(ip.into()),
            Some(Host::Ipv6(ip)) => Some(ip.into()),
        };

        // ! An IP literal never reaches the DNS resolver that guards the
        // other targets, so it is checked here.
        if literal.is_some_and(|ip| !allow_private && !is_public_ip(ip)) {
            return Err(TargetError::PrivateAddress);
        }

        Ok(Self { url, allow_private })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub attempts: u32,
    pub first_delay: Duration,
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            attempts: 6,
            first_delay: Duration::from_secs(5),
            max_delay: Duration::from_secs(5 * 60),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub message_id: String,
    pub attempts: u32,
}

#[derive(Serialize)]
struct Envelope<'a, T> {
    #[serde(rename = "type")]
    event_type: &'a str,
    timestamp: Timestamp,
    data: &'a T,
}

pub struct WebhookSender {
    public_only: reqwest::Client,
    any_target: reqwest::Client,
    retry: RetryPolicy,
}

impl WebhookSender {
    pub fn new(user_agent: &str, retry: RetryPolicy) -> Result<Self, WebhookError> {
        // ! Checking each address at connect time, not once before, keeps a
        // DNS answer that changes between the check and the request
        // (rebinding) from reaching a private address. A proxy would resolve
        // the name itself, past this check.
        let public_only = reqwest::Client::builder()
            .user_agent(user_agent)
            .timeout(DELIVERY_TIMEOUT)
            .redirect(Policy::none())
            .no_proxy()
            .dns_resolver(Arc::new(PublicOnlyResolver))
            .build()
            .map_err(WebhookError::Client)?;
        let any_target = reqwest::Client::builder()
            .user_agent(user_agent)
            .timeout(DELIVERY_TIMEOUT)
            .redirect(Policy::none())
            .build()
            .map_err(WebhookError::Client)?;

        Ok(Self {
            public_only,
            any_target,
            retry,
        })
    }

    pub async fn deliver<T: Serialize>(
        &self,
        target: &WebhookTarget,
        secret: &WebhookSecret,
        event_type: &str,
        data: &T,
        cancel: &CancellationToken,
    ) -> Result<Delivery, WebhookError> {
        let body = serde_json::to_vec(&Envelope {
            event_type,
            timestamp: Timestamp::now(),
            data,
        })
        .map_err(WebhookError::Encode)?;
        let body = bytes::Bytes::from(body);
        let message_id = new_message_id();
        let client = if target.allow_private {
            &self.any_target
        } else {
            &self.public_only
        };
        let mut delay = self.retry.first_delay;
        let mut last_status = None;

        for attempt in 1..=self.retry.attempts {
            let timestamp = Timestamp::now().as_second();
            let request = client
                .post(target.url.clone())
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .header(ID_HEADER, &message_id)
                .header(TIMESTAMP_HEADER, timestamp)
                .header(SIGNATURE_HEADER, secret.sign(&message_id, timestamp, &body))
                .body(body.clone());
            let result = tokio::select! {
                () = cancel.cancelled() => return Err(WebhookError::Cancelled),
                result = request.send() => result,
            };

            match result {
                Ok(response) if response.status().is_success() => {
                    return Ok(Delivery {
                        message_id,
                        attempts: attempt,
                    });
                }
                Ok(response) if is_retryable(response.status()) => {
                    last_status = Some(response.status().as_u16());
                }
                Ok(response) => {
                    return Err(WebhookError::Rejected {
                        status: response.status().as_u16(),
                    });
                }
                Err(error) => {
                    if let Some(refusal) = target_refusal(&error) {
                        return Err(WebhookError::Target(refusal));
                    }

                    // ! A request that could not even be built (a header or
                    // an address it refuses) fails the same way every time.
                    if error.is_builder() {
                        return Err(WebhookError::Client(error));
                    }

                    last_status = None;
                }
            }

            if attempt < self.retry.attempts {
                tokio::select! {
                    () = cancel.cancelled() => return Err(WebhookError::Cancelled),
                    () = tokio::time::sleep(delay) => {}
                }

                delay = delay.saturating_mul(2).min(self.retry.max_delay);
            }
        }

        Err(WebhookError::Exhausted {
            attempts: self.retry.attempts,
            last_status,
        })
    }
}

fn new_message_id() -> String {
    let id: [u8; MESSAGE_ID_BYTES] = rand::random();

    format!("msg_{}", hex::encode(id))
}

fn is_retryable(status: StatusCode) -> bool {
    status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

fn target_refusal(error: &reqwest::Error) -> Option<TargetError> {
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(error);

    while let Some(current) = source {
        if let Some(refusal) = current.downcast_ref::<TargetError>() {
            return Some(*refusal);
        }

        source = current.source();
    }

    None
}

// ! Refuses, at connect time, a name that resolves to any private, loopback
// or link-local address.
pub(crate) struct PublicOnlyResolver;

impl Resolve for PublicOnlyResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();

        Box::pin(async move {
            let addresses: Vec<SocketAddr> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.collect();

            if addresses.iter().any(|address| !is_public_ip(address.ip())) {
                return Err(TargetError::PrivateAddress.into());
            }

            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}
