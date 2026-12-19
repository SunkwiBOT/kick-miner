// ! The local API's tokens and webhooks in the app's database:
// `local_api_token` (`id` TEXT PRIMARY KEY, `name`, `permissions` and
// `allowlist` as JSON, `hash` in hex, `created_at`, `expires_at`,
// `last_used_at` in seconds) and `local_api_webhook` (`id` TEXT PRIMARY KEY,
// `url` sealed with the settings key, `events` as JSON, `enabled`,
// `allow_private`, the vault-sealed signing secret in `nonce` and
// `ciphertext`, `created_at` in seconds).
//
// Tokens are HMAC-hashed with a per-install key kept beside the vault's own
// key file: losing it only invalidates existing tokens. A webhook secret is
// recoverable (its receiver holds a copy), so it is vault-sealed instead.

use std::net::IpAddr;
use std::path::Path;
use std::sync::Mutex;

use jiff::{SignedDuration, Timestamp};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::{
    authenticate, mint, Denied, IpAllowlist, LocalToken, MintedToken, NewToken, Permission,
    Permissions, TokenHash, TokenKey,
};
use crate::settings_key::SettingsKey;
use crate::sql::{unreadable, Database, DatabaseError};
use crate::vault::{self, Sealed, Vault};

pub const TOKEN_KEY_FILE: &str = "local-api.key";
const WEBHOOK_URL_FIELD: &str = "local_api_webhook.url";
// ! Under the store's lock on every request: a token's last use is written
// at most this often.
const LAST_USE_RESOLUTION: SignedDuration = SignedDuration::from_mins(1);

type Result<T, E = DatabaseError> = std::result::Result<T, E>;

// ! An unreadable key file only ever held the hashes' key, never a secret
// of its own: replacing it signs every existing token out instead of
// refusing to open the whole data folder. A file that cannot be read at
// all is an error: replacing it could sign out tokens over a passing fault.
pub fn load_or_create_token_key(dir: &Path) -> std::io::Result<TokenKey> {
    let path = dir.join(TOKEN_KEY_FILE);

    match std::fs::read_to_string(&path) {
        Ok(existing) => {
            let existing = Zeroizing::new(existing);

            if let Ok(bytes) = hex::FromHex::from_hex(existing.trim()) {
                return Ok(TokenKey::from_bytes(bytes));
            }

            tracing::warn!("the local API key file was unreadable: a new one replaces it, and every existing local API token stops working");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    let key = TokenKey::generate();

    crate::fs::replace_private(
        &path,
        Zeroizing::new(hex::encode(key.as_bytes())).as_bytes(),
    )?;

    Ok(key)
}

pub fn tokens(connection: &Connection) -> Result<Vec<LocalToken>> {
    let mut statement = connection
        .prepare(
            "SELECT id, name, permissions, hash, allowlist, created_at, expires_at, last_used_at
             FROM local_api_token ORDER BY created_at",
        )
        .map_err(|error| unreadable("the local API token table", error))?;
    let rows = statement
        .query_map([], TokenRow::read)
        .map_err(|error| unreadable("the local API token table", error))?;
    let mut tokens = Vec::new();

    for row in rows {
        let row = row.map_err(|error| unreadable("a local API token", error))?;

        tokens.push(row.into_token()?);
    }

    Ok(tokens)
}

fn insert_token(connection: &Connection, token: &LocalToken) -> Result<()> {
    let allowlist: Vec<String> = token
        .allowlist
        .entries()
        .iter()
        .map(ToString::to_string)
        .collect();

    connection.execute(
        "INSERT INTO local_api_token(id, name, permissions, hash, allowlist, created_at, expires_at, last_used_at)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            token.id,
            token.name,
            json(&token.permissions, "a local API token's permissions")?,
            token.hash.to_hex(),
            json(&allowlist, "a local API token's allowlist")?,
            token.created_at.as_second(),
            token.expires_at.map(|at| at.as_second()),
            token.last_used_at.map(|at| at.as_second()),
        ],
    )?;

    Ok(())
}

fn json(value: &impl Serialize, what: &'static str) -> Result<String> {
    serde_json::to_string(value).map_err(|error| unreadable(what, error))
}

// ! The token table, read once and kept: a request authenticates against
// memory, never a full table read. Every write goes through here, so the
// copy never drifts from the rows.
pub struct Tokens {
    key: TokenKey,
    cache: Mutex<Option<Vec<LocalToken>>>,
}

impl Tokens {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        Ok(Self::new(load_or_create_token_key(dir)?))
    }

    pub fn new(key: TokenKey) -> Self {
        Self {
            key,
            cache: Mutex::new(None),
        }
    }

    fn with<T>(
        &self,
        database: &impl Database,
        work: impl FnOnce(&mut Vec<LocalToken>) -> Result<T>,
    ) -> Result<T> {
        let mut cache = crate::sync::locked(&self.cache);

        if cache.is_none() {
            *cache = Some(tokens(&database.connection())?);
        }

        work(cache.get_or_insert_with(Vec::new))
    }

    pub fn list(&self, database: &impl Database) -> Result<Vec<LocalToken>> {
        self.with(database, |tokens| Ok(tokens.clone()))
    }

    pub fn mint(
        &self,
        database: &impl Database,
        request: NewToken,
        now: Timestamp,
    ) -> Result<MintedToken> {
        self.with(database, |tokens| {
            let minted = mint(&self.key, request, now);

            insert_token(&database.connection(), &minted.token)?;
            tokens.push(minted.token.clone());

            Ok(minted)
        })
    }

    // ! The revoked token, for its holder's own confirmation; `None` if none had this id.
    pub fn revoke(&self, database: &impl Database, id: &str) -> Result<Option<LocalToken>> {
        self.with(database, |tokens| {
            database
                .connection()
                .execute("DELETE FROM local_api_token WHERE id = ?1", [id])?;

            Ok(tokens
                .iter()
                .position(|token| token.id == id)
                .map(|at| tokens.remove(at)))
        })
    }

    pub fn holds(&self, database: &impl Database, id: &str, secret: &str) -> Result<bool> {
        let hash = self.key.hash(secret);

        self.with(database, |tokens| {
            Ok(tokens
                .iter()
                .any(|token| token.id == id && token.hash == hash))
        })
    }

    // ! The outer error is the database's, the inner one the caller's.
    pub fn authenticate(
        &self,
        database: &impl Database,
        presented: &str,
        ip: IpAddr,
        required: impl Into<Option<Permission>>,
        now: Timestamp,
    ) -> Result<Result<LocalToken, Denied>> {
        self.with(database, |tokens| {
            let mut token =
                match authenticate(&self.key, presented, tokens.iter(), ip, required, now) {
                    Ok(token) => token.clone(),
                    Err(denied) => return Ok(Err(denied)),
                };
            let stale = token
                .last_used_at
                .is_none_or(|at| now.duration_since(at) >= LAST_USE_RESOLUTION);

            if stale {
                match database.connection().execute(
                    "UPDATE local_api_token SET last_used_at = ?2 WHERE id = ?1",
                    params![token.id, now.as_second()],
                ) {
                    Ok(_) => {
                        token.last_used_at = Some(now);

                        if let Some(cached) = tokens.iter_mut().find(|cached| cached.id == token.id)
                        {
                            cached.last_used_at = Some(now);
                        }
                    }
                    Err(error) => {
                        tracing::debug!(%error, "a local API token's last use was not saved")
                    }
                }
            }

            Ok(Ok(token))
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookRecord {
    pub id: String,
    pub url: String,
    // ! The app's event names; empty means every event.
    pub events: Vec<String>,
    pub enabled: bool,
    pub allow_private: bool,
    pub created_at: Timestamp,
}

struct TokenRow {
    id: String,
    name: String,
    permissions: String,
    hash: String,
    allowlist: String,
    created_at: i64,
    expires_at: Option<i64>,
    last_used_at: Option<i64>,
}

impl TokenRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            permissions: row.get(2)?,
            hash: row.get(3)?,
            allowlist: row.get(4)?,
            created_at: row.get(5)?,
            expires_at: row.get(6)?,
            last_used_at: row.get(7)?,
        })
    }

    fn into_token(self) -> Result<LocalToken> {
        let permissions: Permissions = serde_json::from_str(&self.permissions)
            .map_err(|error| unreadable("a local API token's permissions", error))?;
        let hash = TokenHash::from_hex(&self.hash)
            .ok_or_else(|| unreadable("a local API token's hash", "not 64 hex characters"))?;
        let allowlist_entries: Vec<String> = serde_json::from_str(&self.allowlist)
            .map_err(|error| unreadable("a local API token's allowlist", error))?;
        let allowlist = IpAllowlist::parse(allowlist_entries.iter().map(String::as_str))
            .map_err(|error| unreadable("a local API token's allowlist", error))?;
        let second = |what: &'static str, value: i64| {
            Timestamp::from_second(value).map_err(|error| unreadable(what, error))
        };

        Ok(LocalToken {
            id: self.id,
            name: self.name,
            hash,
            permissions,
            allowlist,
            created_at: second("a local API token's creation time", self.created_at)?,
            expires_at: self
                .expires_at
                .map(|at| second("a local API token's expiry", at))
                .transpose()?,
            last_used_at: self
                .last_used_at
                .map(|at| second("a local API token's last use", at))
                .transpose()?,
        })
    }
}

struct WebhookRow {
    id: String,
    url: String,
    events: String,
    enabled: bool,
    allow_private: bool,
    created_at: i64,
}

impl WebhookRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            url: row.get(1)?,
            events: row.get(2)?,
            enabled: row.get(3)?,
            allow_private: row.get(4)?,
            created_at: row.get(5)?,
        })
    }

    fn into_record(self) -> Result<WebhookRecord> {
        Ok(WebhookRecord {
            id: self.id,
            url: self.url,
            events: serde_json::from_str(&self.events)
                .map_err(|error| unreadable("a webhook's events", error))?,
            enabled: self.enabled,
            allow_private: self.allow_private,
            created_at: Timestamp::from_second(self.created_at)
                .map_err(|error| unreadable("a webhook's creation time", error))?,
        })
    }
}

// ! The app's store: its database and the settings key that seals a
// webhook's address (path tokens, `user:pass@`), like its notification
// targets.
pub trait LocalApiStore: Database {
    fn settings_key(&self) -> &SettingsKey;

    fn local_api_webhooks(&self) -> Result<Vec<WebhookRecord>> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT id, url, events, enabled, allow_private, created_at FROM local_api_webhook ORDER BY created_at")
            .map_err(|error| unreadable("the webhook table", error))?;
        let rows = statement
            .query_map([], WebhookRow::read)
            .map_err(|error| unreadable("the webhook table", error))?;
        let mut webhooks = Vec::new();

        for row in rows {
            let row = row.map_err(|error| unreadable("a webhook", error))?;
            let mut record = row.into_record()?;

            self.settings_key()
                .open_fields([(WEBHOOK_URL_FIELD, &mut record.url)]);
            webhooks.push(record);
        }

        Ok(webhooks)
    }

    fn webhook_secret(&self, id: &str, vault: &Vault) -> Result<Option<Zeroizing<String>>> {
        let sealed = self
            .connection()
            .query_row(
                "SELECT nonce, ciphertext FROM local_api_webhook WHERE id = ?1",
                [id],
                |row| {
                    Ok(Sealed {
                        nonce: row.get(0)?,
                        ciphertext: row.get(1)?,
                    })
                },
            )
            .optional()?;
        let Some(sealed) = sealed else {
            return Ok(None);
        };
        let plain = vault.open(secret_row(id), &sealed)?;
        let text = String::from_utf8(plain.to_vec())
            .map_err(|error| unreadable("a webhook secret", error))?;

        Ok(Some(Zeroizing::new(text)))
    }

    fn insert_local_api_webhook(
        &self,
        record: &WebhookRecord,
        secret: &str,
        vault: &Vault,
    ) -> Result<()> {
        let sealed = vault.seal(secret_row(&record.id), secret.as_bytes())?;
        let mut url = record.url.clone();

        self.settings_key()
            .seal_fields([(WEBHOOK_URL_FIELD, &mut url)]);
        self.connection().execute(
            "INSERT INTO local_api_webhook(id, url, events, enabled, allow_private, nonce, ciphertext, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.id,
                url,
                json(&record.events, "a webhook's events")?,
                record.enabled,
                record.allow_private,
                sealed.nonce,
                sealed.ciphertext,
                record.created_at.as_second(),
            ],
        )?;

        Ok(())
    }

    fn update_local_api_webhook(
        &self,
        id: &str,
        url: Option<&str>,
        events: Option<&[String]>,
        enabled: Option<bool>,
    ) -> Result<bool> {
        if url.is_none() && events.is_none() && enabled.is_none() {
            return Ok(false);
        }

        let events = events
            .map(|events| json(&events, "a webhook's events"))
            .transpose()?;
        let url = url.map(|url| {
            let mut sealed = url.to_owned();

            self.settings_key()
                .seal_fields([(WEBHOOK_URL_FIELD, &mut sealed)]);
            sealed
        });

        // ! One statement: a failure part-way never leaves a webhook with its
        // new address and its old events.
        Ok(self.connection().execute(
            "UPDATE local_api_webhook
             SET url = COALESCE(?2, url), events = COALESCE(?3, events), enabled = COALESCE(?4, enabled)
             WHERE id = ?1",
            params![id, url, events, enabled],
        )? > 0)
    }

    fn regenerate_webhook_secret(&self, id: &str, secret: &str, vault: &Vault) -> Result<bool> {
        let sealed = vault.seal(secret_row(id), secret.as_bytes())?;

        Ok(self.connection().execute(
            "UPDATE local_api_webhook SET nonce = ?2, ciphertext = ?3 WHERE id = ?1",
            params![id, sealed.nonce, sealed.ciphertext],
        )? > 0)
    }

    fn delete_local_api_webhook(&self, id: &str) -> Result<bool> {
        Ok(self
            .connection()
            .execute("DELETE FROM local_api_webhook WHERE id = ?1", [id])?
            > 0)
    }
}

fn secret_row(id: &str) -> vault::Row<'_> {
    vault::Row {
        table: "local_api_webhook",
        column: "secret",
        key: id,
    }
}

// ! Inside the app's rekey transaction, beside its other vault-sealed rows.
pub fn reseal_webhook_secrets(
    connection: &Connection,
    current: &Vault,
    next: &Vault,
    unreadable: vault::Unreadable,
) -> Result<()> {
    let sealed: Vec<(String, Sealed)> = connection
        .prepare("SELECT id, nonce, ciphertext FROM local_api_webhook ORDER BY id")?
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                Sealed {
                    nonce: row.get(1)?,
                    ciphertext: row.get(2)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;

    for (id, secret) in sealed {
        let Some(resealed) = vault::reseal(current, next, secret_row(&id), &secret, unreadable)?
        else {
            continue;
        };

        connection.execute(
            "UPDATE local_api_webhook SET nonce = ?2, ciphertext = ?3 WHERE id = ?1",
            params![id, resealed.nonce, resealed.ciphertext],
        )?;
    }

    Ok(())
}
