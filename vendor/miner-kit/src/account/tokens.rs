use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::Secret;

pub use crate::store::StoreError;

// ! A refresh token works once: `save` must replace the whole pair in one
// write (one sealed row), or a crash between two writes leaves a used
// refresh token behind, and using it again revokes the whole sign-in.
pub trait TokenStore: Send + Sync {
    fn load(&self) -> Result<Option<TokenPair>, StoreError>;
    fn save(&self, tokens: &TokenPair) -> Result<(), StoreError>;
    fn clear(&self) -> Result<(), StoreError>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenPair {
    access_token: Secret,
    refresh_token: Secret,
    access_expires_at: Timestamp,
}

impl TokenPair {
    pub fn access_expires_at(&self) -> Timestamp {
        self.access_expires_at
    }

    pub(crate) fn access_token(&self) -> AccessToken {
        AccessToken(self.access_token.clone())
    }

    pub(crate) fn refresh_token(&self) -> &Secret {
        &self.refresh_token
    }

    pub(crate) fn is_fresh(&self, now: Timestamp, margin: Duration) -> bool {
        let margin = SignedDuration::try_from(margin).unwrap_or(SignedDuration::MAX);

        now.checked_add(margin)
            .is_ok_and(|limit| limit < self.access_expires_at)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessToken(Secret);

impl AccessToken {
    pub fn expose(&self) -> &str {
        self.0.expose()
    }
}

#[derive(Deserialize)]
pub(crate) struct TokenResponse {
    access_token: Secret,
    refresh_token: Secret,
    token_type: String,
    expires_in: u64,
}

impl TokenResponse {
    pub(crate) fn into_pair(self, received_at: Timestamp) -> Result<TokenPair, String> {
        if !self.token_type.eq_ignore_ascii_case("bearer") {
            return Err(format!("token type {}", self.token_type));
        }

        let lifetime = SignedDuration::from_secs(
            i64::try_from(self.expires_in).map_err(|_| "token lifetime")?,
        );
        let access_expires_at = received_at
            .checked_add(lifetime)
            .map_err(|_| "token lifetime")?;

        Ok(TokenPair {
            access_token: self.access_token,
            refresh_token: self.refresh_token,
            access_expires_at,
        })
    }
}
