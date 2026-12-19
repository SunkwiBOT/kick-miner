use std::fmt;
use std::net::IpAddr;

use base64::Engine;
use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use jiff::{SignedDuration, Timestamp};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::{IpAllowlist, Permission, Permissions};
use crate::Secret;

pub const LOCAL_TOKEN_PREFIX: &str = "mkt_";

const KEY_BYTES: usize = 32;
const TOKEN_BYTES: usize = 32;
const ID_BYTES: usize = 8;
const HASH_BYTES: usize = 32;

pub struct TokenKey(Zeroizing<[u8; KEY_BYTES]>);

impl TokenKey {
    pub fn generate() -> Self {
        let mut key = Zeroizing::new([0; KEY_BYTES]);

        rand::fill(&mut key[..]);

        Self(key)
    }

    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }

    pub fn hash(&self, token: &str) -> TokenHash {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.0[..]).expect("HMAC accepts a key of any length");

        mac.update(token.as_bytes());

        TokenHash(mac.finalize().into_bytes().into())
    }
}

impl fmt::Debug for TokenKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TokenKey([redacted])")
    }
}

#[derive(Debug, Clone, Copy, Eq)]
pub struct TokenHash([u8; HASH_BYTES]);

impl TokenHash {
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    pub fn from_hex(value: &str) -> Option<Self> {
        let mut bytes = [0; HASH_BYTES];

        hex::decode_to_slice(value, &mut bytes).ok()?;

        Some(Self(bytes))
    }
}

impl PartialEq for TokenHash {
    fn eq(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

impl Serialize for TokenHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for TokenHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;

        Self::from_hex(&value)
            .ok_or_else(|| D::Error::custom("a token hash is 64 hexadecimal characters"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TokenExpiry {
    Never,
    ThirtyDays,
    NinetyDays,
    OneYear,
}

impl TokenExpiry {
    pub fn expires_at(self, created_at: Timestamp) -> Option<Timestamp> {
        let days = match self {
            Self::Never => return None,
            Self::ThirtyDays => 30,
            Self::NinetyDays => 90,
            Self::OneYear => 365,
        };

        // ! Saturated, never `None`: an expiring token must not turn into one
        // that never expires.
        Some(
            created_at
                .checked_add(SignedDuration::from_hours(days * 24))
                .unwrap_or(Timestamp::MAX),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalToken {
    pub id: String,
    pub name: String,
    pub hash: TokenHash,
    pub permissions: Permissions,
    pub allowlist: IpAllowlist,
    pub created_at: Timestamp,
    pub expires_at: Option<Timestamp>,
    pub last_used_at: Option<Timestamp>,
}

impl LocalToken {
    pub fn is_expired(&self, now: Timestamp) -> bool {
        self.expires_at.is_some_and(|expires_at| now >= expires_at)
    }

    // ! `None` asks for no permission at all: only that the token is valid
    // here and now (signing itself out, telling what it may do).
    pub fn authorize(
        &self,
        ip: IpAddr,
        required: impl Into<Option<Permission>>,
        now: Timestamp,
    ) -> Result<(), Denied> {
        if self.is_expired(now) {
            return Err(Denied::Expired);
        }

        if !self.allowlist.allows(ip) {
            return Err(Denied::AddressNotAllowed);
        }

        match required.into() {
            Some(required) if !self.permissions.allows(required) => {
                Err(Denied::MissingPermission(required))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewToken {
    pub name: String,
    pub permissions: Permissions,
    pub allowlist: IpAllowlist,
    pub expiry: TokenExpiry,
}

#[derive(Debug, Clone)]
pub struct MintedToken {
    pub secret: Secret,
    pub token: LocalToken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    #[error("unknown token")]
    UnknownToken,
    #[error("the token expired")]
    Expired,
    #[error("the token is not allowed from this address")]
    AddressNotAllowed,
    #[error("the token lacks the {0} permission")]
    MissingPermission(Permission),
}

pub fn mint(key: &TokenKey, request: NewToken, now: Timestamp) -> MintedToken {
    let mut raw = Zeroizing::new([0; TOKEN_BYTES]);

    rand::fill(&mut raw[..]);

    let mut secret = String::with_capacity(LOCAL_TOKEN_PREFIX.len() + TOKEN_BYTES.div_ceil(3) * 4);

    secret.push_str(LOCAL_TOKEN_PREFIX);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode_string(&raw[..], &mut secret);

    let id: [u8; ID_BYTES] = rand::random();
    let token = LocalToken {
        id: hex::encode(id),
        name: request.name,
        hash: key.hash(&secret),
        permissions: request.permissions,
        allowlist: request.allowlist,
        created_at: now,
        expires_at: request.expiry.expires_at(now),
        last_used_at: None,
    };

    MintedToken {
        secret: Secret::new(secret),
        token,
    }
}

pub fn authenticate<'a>(
    key: &TokenKey,
    presented: &str,
    tokens: impl IntoIterator<Item = &'a LocalToken>,
    ip: IpAddr,
    required: impl Into<Option<Permission>>,
    now: Timestamp,
) -> Result<&'a LocalToken, Denied> {
    if !presented.starts_with(LOCAL_TOKEN_PREFIX) {
        return Err(Denied::UnknownToken);
    }

    let hash = key.hash(presented);
    let token = tokens
        .into_iter()
        .find(|token| token.hash == hash)
        .ok_or(Denied::UnknownToken)?;

    token.authorize(ip, required, now)?;

    Ok(token)
}
