mod accounts;
mod follow_sync;
mod history;
mod milestones;
mod predictions;
mod requests;
mod site_account;

pub(crate) use accounts::chosen_avatar;
pub use accounts::{AccountRecord, AccountSource, Credential};
pub use history::{
    DayFigures, HistoryCurveFilter, HistoryExportFilter, HistoryFilter, HistoryStatsFilter,
};

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use jiff::Timestamp;
use miner_kit::local_api::store::LocalApiStore;
use miner_kit::settings_key::{OpenedFields, SettingsKey};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{AccountSettings, GlobalSettings};
use crate::error::{Error, Result};
use crate::requests::RequestFilter;
use miner_kit::vault::{Sealed, Unreadable, Vault, VaultMode};

// ! Sealed into every vault: changing it, even for the app's new name, locks
// every existing vault.
const VAULT_CHECK: &[u8] = b"kick-miner vault check";

const DATABASE_FILE: &str = "miner.db";
const GLOBAL_SETTINGS_KEY: &str = "global";
const PASSWORD_KEPT_KEY: &str = "dashboard_password_kept";
const VAULT_MODE_KEY: &str = "vault_mode";
const VAULT_SALT_KEY: &str = "vault_salt";
const VAULT_CHECK_KEY: &str = "vault_check";
const PRUNE_BATCH: usize = 5000;
const PRUNE_PAUSE: Duration = Duration::from_millis(5);

// ! The newest app version that opened the folder: an older one refuses it
// rather than misread a format it does not know.
const APP_VERSION_KEY: &str = "app_version";

// ! There is no migration: data this build cannot read is never replaced by
// defaults, the user is told to start from an empty folder.
const FOREIGN_DATA: &str =
    "the data folder is damaged: copy it somewhere safe, then delete it and sign in again";

// ! `SettingsKey::load_or_create` refuses rather than silently replace a
// missing or unreadable key and orphan whatever it sealed; this is the
// recovery sentence the app shows on top of its own message.
const SETTINGS_KEY_RECOVERY: &str = "restore settings.key from a backup of this data folder (see the FAQ, \"Where is my data?\"); there is no other way to recover what it sealed";

// ! `secure_delete`: a deleted row (an old sealed credential) is
// overwritten, not left in a free page. `temp_store = MEMORY`: the Docker
// image has no writable temp directory, so a sort that spills to a temp
// file fails with "disk I/O error".
const SETUP_PRAGMAS: &str =
    "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;
     PRAGMA secure_delete = ON; PRAGMA temp_store = MEMORY;";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS setting (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS account (
    id           TEXT PRIMARY KEY,
    login        TEXT NOT NULL,
    display_name TEXT NOT NULL,
    avatar_url   TEXT,
    settings     TEXT NOT NULL,
    position     INTEGER NOT NULL,
    created_at   INTEGER NOT NULL,
    nickname     TEXT,
    avatar_seed  TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS credential (
    account_id TEXT PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
    nonce      TEXT NOT NULL,
    ciphertext TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS history (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT NOT NULL,
    at         INTEGER NOT NULL,
    kind       TEXT NOT NULL,
    title      TEXT NOT NULL,
    detail     TEXT,
    context    TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS history_account ON history(account_id, id DESC);
CREATE INDEX IF NOT EXISTS history_at ON history(at);
CREATE INDEX IF NOT EXISTS history_kind ON history(kind);

CREATE TABLE IF NOT EXISTS request (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT,
    at         INTEGER NOT NULL,
    kind       TEXT NOT NULL,
    target     TEXT NOT NULL,
    socket     TEXT,
    outcome    TEXT NOT NULL,
    status     INTEGER,
    detail     TEXT,
    duration   INTEGER NOT NULL,
    count      INTEGER,
    longest    INTEGER,
    method     TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS account_source (
    account_id TEXT PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
    source     TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS follow_sync (
    account_id TEXT PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
    state      TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS streamer_milestone (
    account_id TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    login      TEXT NOT NULL,
    kind       TEXT NOT NULL,
    value      INTEGER NOT NULL,
    reached_at INTEGER NOT NULL,
    PRIMARY KEY (account_id, login, kind, value)
) STRICT;

CREATE TABLE IF NOT EXISTS account_token (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    nonce      TEXT NOT NULL,
    ciphertext TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS local_api_token (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    permissions  TEXT NOT NULL,
    hash         TEXT NOT NULL,
    allowlist    TEXT NOT NULL,
    created_at   INTEGER NOT NULL,
    expires_at   INTEGER,
    last_used_at INTEGER
) STRICT;

CREATE TABLE IF NOT EXISTS local_api_webhook (
    id            TEXT PRIMARY KEY,
    url           TEXT NOT NULL,
    events        TEXT NOT NULL,
    enabled       INTEGER NOT NULL,
    allow_private INTEGER NOT NULL,
    nonce         TEXT NOT NULL,
    ciphertext    TEXT NOT NULL,
    created_at    INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS prediction (
    account_id      TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    id              TEXT NOT NULL,
    channel         TEXT NOT NULL,
    title           TEXT NOT NULL,
    created_at      INTEGER NOT NULL,
    window_seconds  INTEGER NOT NULL,
    locked_at       INTEGER,
    ended_at        INTEGER,
    status          TEXT NOT NULL,
    winning_outcome TEXT,
    bet_at          INTEGER,
    strategy        TEXT,
    pick            TEXT,
    pick_reason     TEXT,
    stake           INTEGER,
    result          TEXT,
    payout          INTEGER,
    skip            TEXT,
    PRIMARY KEY (account_id, id)
) STRICT;
CREATE INDEX IF NOT EXISTS prediction_created ON prediction(created_at);

CREATE TABLE IF NOT EXISTS prediction_outcome (
    account_id    TEXT NOT NULL,
    prediction_id TEXT NOT NULL,
    id            TEXT NOT NULL,
    position      INTEGER NOT NULL,
    title         TEXT NOT NULL,
    color         TEXT NOT NULL,
    bet_points    INTEGER,
    bet_users     INTEGER,
    bet_odds      REAL,
    close_points  INTEGER,
    close_users   INTEGER,
    close_odds    REAL,
    PRIMARY KEY (account_id, prediction_id, id),
    FOREIGN KEY (account_id, prediction_id) REFERENCES prediction(account_id, id) ON DELETE CASCADE
) STRICT;
";

// ! Says where and how the data broke, never the stored value: settings hold
// proxy passwords and webhook URLs.
fn foreign_data(what: &str, detail: impl fmt::Display) -> Error {
    Error::Storage(format!("{what} unreadable ({detail}): {FOREIGN_DATA}"))
}

pub(crate) fn foreign_data_error(error: &impl fmt::Display) -> Error {
    Error::Storage(format!("{error}: {FOREIGN_DATA}"))
}

fn json_error(error: &serde_json::Error) -> String {
    format!(
        "{:?} error at line {}, column {}",
        error.classify(),
        error.line(),
        error.column()
    )
}

// ! A build of `main` carries code newer than any release.
fn version_rank(version: &str) -> Option<(bool, semver::Version)> {
    semver::Version::parse(version)
        .ok()
        .map(|parsed| (version == crate::UNRELEASED_VERSION, parsed))
}

fn put_setting(connection: &Connection, key: &str, value: &str) -> Result<()> {
    connection.execute(
        "INSERT INTO setting(key, value) VALUES(?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(rename = "VaultStatusType")]
pub struct VaultStatus {
    pub mode: VaultMode,
    pub unlocked: bool,
}

#[derive(Clone)]
pub struct Store {
    connection: Arc<Mutex<Connection>>,
    pub dir: PathBuf,
    settings_key: Arc<SettingsKey>,
}

// ! Before this version changes anything in the folder: the way back to the older version that
// wrote it, its database and keys copied once; then a folder a newer version wrote is refused as
// it is, before the schema, the settings key or a migration touches it.
fn back_up_and_check_version(dir: &Path, connection: &Connection, app_version: &str) -> Result<()> {
    let has_settings: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'setting')",
        [],
        |row| row.get(0),
    )?;

    if !has_settings {
        return Ok(());
    }

    let stored: Option<String> = connection
        .query_row(
            "SELECT value FROM setting WHERE key = ?1",
            [APP_VERSION_KEY],
            |row| row.get(0),
        )
        .optional()?;
    let Some(stored) = stored else {
        return Ok(());
    };

    miner_kit::upgrade::back_up_before_upgrade(
        dir,
        connection,
        DATABASE_FILE,
        &stored,
        app_version,
        miner_kit::predictions::upgrade::changes_bets(connection)?,
    )
    .map_err(|error| {
            Error::Storage(format!(
                "{error}: version {app_version} changes the data folder of version {stored} only once it is copied"
            ))
        })?;

    match (version_rank(&stored), version_rank(app_version)) {
        (None, _) => Err(foreign_data("the app version", "not a version")),
        (Some(stored_rank), Some(current)) if stored_rank > current => {
            Err(Error::NewerData(stored))
        }
        _ => Ok(()),
    }
}

// ! The releases before the nickname or the chosen picture created the table without its column.
fn add_account_columns(connection: &Connection) -> Result<()> {
    for column in ["nickname", "avatar_seed"] {
        let present: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('account') WHERE name = ?1)",
            [column],
            |row| row.get(0),
        )?;

        if !present {
            connection.execute_batch(&format!("ALTER TABLE account ADD COLUMN {column} TEXT"))?;
        }
    }

    Ok(())
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        miner_kit::fs::private_dir(dir).map_err(|e| Error::Storage(e.to_string()))?;

        let path = dir.join(DATABASE_FILE);

        create_private(&path)?;

        let connection = Connection::open(&path)?;

        Self::finish_open(dir, connection, crate::VERSION)
    }

    // ! A second connection to the same database, for a writer that keeps its
    // own (the kick-alerts.com stats queue): same pragmas as the main one.
    pub(crate) fn connect(&self) -> Result<Connection> {
        let connection = Connection::open(self.dir.join(DATABASE_FILE))?;

        connection.execute_batch(SETUP_PRAGMAS)?;

        Ok(connection)
    }

    // ! One transaction from the schema to the version mark: a start refused on
    // the way (or stopped) leaves the folder as it was found. On an error the
    // connection is dropped with it, which rolls it back.
    fn finish_open(dir: &Path, connection: Connection, app_version: &str) -> Result<Self> {
        connection.execute_batch(SETUP_PRAGMAS)?;
        back_up_and_check_version(dir, &connection, app_version)?;
        connection.execute_batch("BEGIN IMMEDIATE")?;
        connection.execute_batch(SCHEMA)?;
        connection.execute_batch(miner_kit::predictions::store::SCHEMA)?;
        connection.execute_batch(miner_kit::predictions::bets::SCHEMA)?;
        connection.execute_batch(miner_kit::predictions::journal::SCHEMA)?;
        connection.execute_batch(miner_kit::watches::SCHEMA)?;
        add_account_columns(&connection)?;

        let settings_key = SettingsKey::load_or_create(dir).map_err(|error| {
            use miner_kit::settings_key::SettingsKeyError;

            match error {
                SettingsKeyError::Missing { .. } | SettingsKeyError::Mismatch { .. } => {
                    Error::Storage(format!("{error}: {SETTINGS_KEY_RECOVERY}"))
                }
                other => Error::Storage(other.to_string()),
            }
        })?;
        let store = Self {
            connection: Arc::new(Mutex::new(connection)),
            dir: dir.to_owned(),
            settings_key: Arc::new(settings_key),
        };

        miner_kit::predictions::upgrade::upgrade(&store.lock())
            .map_err(|error| foreign_data_error(&error))?;
        store.verify()?;
        store.set_setting(APP_VERSION_KEY, app_version)?;
        store.lock().execute_batch("COMMIT")?;

        Ok(store)
    }

    // ! At a clean stop: the write-ahead log goes back into the database file, so
    // the folder holds one whole database, as a copy of `miner.db` alone expects.
    pub fn checkpoint(&self) {
        if let Err(error) = self
            .lock()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        {
            tracing::warn!(%error, "the database's write-ahead log could not be emptied");
        }
    }

    // ! For a value kept outside the schema entirely (Supervisor
    // discovery's saved secret, in its own JSON file beside the database):
    // the same settings key as every other secret this store keeps.
    pub fn settings_key(&self) -> &SettingsKey {
        &self.settings_key
    }

    pub(super) fn sealed_account_settings(&self, settings: &AccountSettings) -> Result<String> {
        let mut sealed = settings.clone();

        self.settings_key.seal_fields(sealed.secrets_mut());

        Ok(serde_json::to_string(&sealed)?)
    }

    fn verify(&self) -> Result<()> {
        self.global_settings()?;
        self.vault_mode()?;
        self.accounts()?;
        self.lock()
            .prepare("SELECT account_id, nonce, ciphertext FROM credential")
            .map_err(|error| foreign_data("the credential table", error))?;
        self.lock()
            .prepare("SELECT nonce, ciphertext FROM account_token")
            .map_err(|error| foreign_data("the kick-alerts.com sign-in", error))?;
        self.lock()
            .prepare("SELECT id, nonce, ciphertext FROM local_api_webhook")
            .map_err(|error| foreign_data("the webhook table", error))?;
        miner_kit::local_api::store::tokens(&self.lock())?;
        self.local_api_webhooks()?;
        self.history(&HistoryFilter::default(), None, 1)?;
        miner_kit::requests::sqlite::page(
            &self.lock(),
            &RequestFilter::default(),
            Timestamp::now(),
            0,
            None,
            1,
        )?;

        Ok(())
    }

    // ! Batches with pauses between: a long journal never holds back the accounts' writes. `more`:
    // what the statement binds after its key and the size of a batch.
    fn delete_in_batches(
        &self,
        sql: &str,
        key: &dyn rusqlite::ToSql,
        more: &[&dyn rusqlite::ToSql],
    ) -> Result<usize> {
        let batch = PRUNE_BATCH as i64;
        let mut bound: Vec<&dyn rusqlite::ToSql> = vec![key, &batch];
        let mut deleted = 0;

        bound.extend_from_slice(more);

        loop {
            let removed = self.lock().execute(sql, bound.as_slice())?;

            deleted += removed;

            if removed < PRUNE_BATCH {
                return Ok(deleted);
            }

            std::thread::sleep(PRUNE_PAUSE);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        miner_kit::sync::locked(&self.connection)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .lock()
            .query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        put_setting(&self.lock(), key, value)
    }

    pub fn delete_setting(&self, key: &str) -> Result<()> {
        self.lock()
            .execute("DELETE FROM setting WHERE key = ?1", [key])?;

        Ok(())
    }

    pub fn global_settings(&self) -> Result<GlobalSettings> {
        self.load_global_settings().map(|(settings, _)| settings)
    }

    // ! With the fields this key could not open: a proxy among them is set
    // but unusable, never the same as no proxy.
    pub fn load_global_settings(&self) -> Result<(GlobalSettings, OpenedFields)> {
        let Some(json) = self.get_setting(GLOBAL_SETTINGS_KEY)? else {
            return Ok((GlobalSettings::default(), OpenedFields::default()));
        };
        let mut settings: GlobalSettings = serde_json::from_str(&json)
            .map_err(|error| foreign_data("the app settings", json_error(&error)))?;
        let opened = self.settings_key.open_fields(settings.secrets_mut());

        Ok((settings, opened))
    }

    pub fn save_global_settings(&self, settings: &GlobalSettings) -> Result<()> {
        let mut sealed = settings.clone();

        self.settings_key.seal_fields(sealed.secrets_mut());

        if let Some(json) = self.get_setting(GLOBAL_SETTINGS_KEY)? {
            let mut stored: GlobalSettings = serde_json::from_str(&json)
                .map_err(|error| foreign_data("the app settings", json_error(&error)))?;

            self.keep_unreadable(sealed.secrets_mut(), stored.secrets_mut());
        }

        self.set_setting(GLOBAL_SETTINGS_KEY, &serde_json::to_string(&sealed)?)
    }

    // ! A value this key cannot open is cleared in memory only: saving the
    // settings read with it writes the stored ciphertext back instead of
    // that empty value, so the right key still opens it later. A value
    // entered anew replaces it. Whether one was kept.
    pub(super) fn keep_unreadable<'n, 's>(
        &self,
        saving: impl IntoIterator<Item = (&'static str, &'n mut String)>,
        stored: impl IntoIterator<Item = (&'static str, &'s mut String)>,
    ) -> bool {
        let mut kept = false;

        for ((field, value), (_, before)) in saving.into_iter().zip(stored) {
            if value.is_empty()
                && SettingsKey::is_sealed(before)
                && self.settings_key.open(field, before).is_err()
            {
                *value = std::mem::take(before);
                kept = true;
            }
        }

        kept
    }

    pub fn vault_mode(&self) -> Result<VaultMode> {
        match self.get_setting(VAULT_MODE_KEY)? {
            Some(name) => VaultMode::from_name(&name)
                .ok_or_else(|| foreign_data("the vault mode", "unknown name")),
            None => Ok(VaultMode::KeyFile),
        }
    }

    pub fn open_default_vault(&self) -> Result<Option<Vault>> {
        match self.vault_mode()? {
            VaultMode::KeyFile => Ok(Some(Vault::from_key_file(
                &self.dir,
                !self.has_sealed_rows()?,
            )?)),
            VaultMode::Passphrase => Ok(None),
        }
    }

    // ! Anything the vault sealed: an account's session, the site sign-in or
    // a webhook's secret. While one exists, a missing key file is one to
    // restore, never one to make anew (which would orphan them all).
    pub fn has_sealed_rows(&self) -> Result<bool> {
        Ok(self.lock().query_row(
            "SELECT EXISTS(SELECT 1 FROM credential)
                 OR EXISTS(SELECT 1 FROM account_token)
                 OR EXISTS(SELECT 1 FROM local_api_webhook)",
            [],
            |row| row.get(0),
        )?)
    }

    pub fn note_password_kept(&self) -> Result<()> {
        self.set_setting(PASSWORD_KEPT_KEY, "1")
    }

    // ! Anything a stranger would take, or could have left, and any sign that someone once had the
    // dashboard. A server started and never opened holds none of it.
    pub fn in_use(&self) -> Result<bool> {
        Ok(self.has_sealed_rows()?
            || self.lock().query_row(
                "SELECT EXISTS(SELECT 1 FROM account)
                     OR EXISTS(SELECT 1 FROM local_api_token)
                     OR EXISTS(SELECT 1 FROM setting WHERE key IN (?1, ?2))",
                [GLOBAL_SETTINGS_KEY, PASSWORD_KEPT_KEY],
                |row| row.get(0),
            )?)
    }

    pub fn unlock_with_passphrase(&self, passphrase: &str) -> Result<Vault> {
        let salt = self
            .get_setting(VAULT_SALT_KEY)?
            .ok_or(Error::InvalidVault)?;
        let check: Sealed = serde_json::from_str(
            &self
                .get_setting(VAULT_CHECK_KEY)?
                .ok_or(Error::InvalidVault)?,
        )
        .map_err(|_| Error::InvalidVault)?;
        let vault = Vault::from_passphrase(passphrase, &salt)?;

        vault.verify(&check, VAULT_CHECK)?;

        Ok(vault)
    }

    pub fn rekey(
        &self,
        current: &Vault,
        next: &Vault,
        mode: VaultMode,
        salt: Option<&str>,
    ) -> Result<()> {
        let passphrase = match mode {
            VaultMode::Passphrase => Some((
                salt.ok_or(Error::InvalidVault)?,
                serde_json::to_string(&next.check_blob(VAULT_CHECK)?)?,
            )),
            VaultMode::KeyFile => None,
        };
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        reseal(&transaction, current, next, Unreadable::Refuse)?;
        put_setting(&transaction, VAULT_MODE_KEY, mode.as_str())?;

        match &passphrase {
            Some((salt, check)) => {
                put_setting(&transaction, VAULT_SALT_KEY, salt)?;
                put_setting(&transaction, VAULT_CHECK_KEY, check)?;
            }
            None => {
                transaction.execute(
                    "DELETE FROM setting WHERE key IN (?1, ?2)",
                    params![VAULT_SALT_KEY, VAULT_CHECK_KEY],
                )?;
            }
        }

        transaction.commit()?;

        // ! The credentials sealed with the old key leave the write-ahead log for
        // good; best effort, the new ones are committed already.
        if let Err(error) = connection.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);") {
            tracing::debug!(%error, "the write-ahead log was not emptied after the rekey");
        }

        // ! Only once the passphrase seals everything: the old key opens
        // nothing any more.
        if passphrase.is_some() {
            miner_kit::vault::remove_key_file(&self.dir);
        }

        Ok(())
    }
}

// ! Created private before SQLite opens it, so the file is never readable by
// others, not even for an instant; SQLite gives its -wal and -shm files the
// same mode.
fn create_private(path: &Path) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();

    options.write(true).create(true).truncate(false);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;

        options.mode(0o600);
    }

    options
        .open(path)
        .map_err(|error| Error::Storage(error.to_string()))?;

    Ok(())
}

impl miner_kit::sql::Database for Store {
    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.lock()
    }
}

impl LocalApiStore for Store {
    fn settings_key(&self) -> &SettingsKey {
        &self.settings_key
    }
}

// ! Every vault-sealed row, opened with `current` and sealed with `next`.
fn reseal(
    transaction: &Connection,
    current: &Vault,
    next: &Vault,
    unreadable: Unreadable,
) -> Result<()> {
    let sealed: Vec<(String, Sealed)> = transaction
        .prepare("SELECT account_id, nonce, ciphertext FROM credential ORDER BY account_id")?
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

    for (account_id, credential) in sealed {
        let row = accounts::credential_row(&account_id);
        let Some(resealed) = miner_kit::vault::reseal(current, next, row, &credential, unreadable)?
        else {
            continue;
        };

        transaction.execute(
            "UPDATE credential SET nonce = ?2, ciphertext = ?3 WHERE account_id = ?1",
            params![account_id, resealed.nonce, resealed.ciphertext],
        )?;
    }

    miner_kit::local_api::store::reseal_webhook_secrets(transaction, current, next, unreadable)?;
    site_account::reseal(transaction, current, next, unreadable)
}
