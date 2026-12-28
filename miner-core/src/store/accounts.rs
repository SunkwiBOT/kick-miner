use std::collections::HashMap;
use std::fmt;

use jiff::Timestamp;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zeroize::Zeroizing;

use miner_kit::settings_key::OpenedFields;

use super::follow_sync::write_follow_sync;
use super::{foreign_data, json_error, Store};
use crate::config::AccountSettings;
use crate::error::{Error, Result};
use crate::kick::auth::Session;
use miner_kit::chosen_avatar::ChosenAvatar;
use miner_kit::follow_sync::FollowSyncState;
use miner_kit::predictions::store::{PRUNE_ACCOUNT_SQL, SNAPSHOTS_OF_ACCOUNT_SQL};
use miner_kit::vault::{Row, Sealed, Vault};

const MASKED: &str = "[redacted]";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum AccountSource {
    // ! Added in one click by the browser extension, while it did that: read back, never written.
    #[default]
    Extension,
    ImportedToken,
}

impl AccountSource {
    // ! Round-tripped through serde (the same `SCREAMING_SNAKE_CASE`
    // rename as the type derives), so the stored string can never drift
    // from the variant names declared on the enum.
    fn as_str(self) -> String {
        match serde_json::to_value(self) {
            Ok(serde_json::Value::String(value)) => value,
            _ => unreachable!("AccountSource serializes to a string"),
        }
    }

    fn parse(value: &str) -> Self {
        serde_json::from_value(serde_json::Value::String(value.to_owned())).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRecord {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    // ! The user's own name for the account, shown for the platform's inside the app and its
    // notifications: written by `save_account_nickname` alone, never by a sign-in or a profile read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    // ! The seed of the picture the user drew for it, shown and written likewise
    // (`save_account_avatar`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_seed: Option<String>,
    pub settings: AccountSettings,
    pub position: i64,
    pub created_at: Timestamp,
    #[serde(default)]
    pub source: AccountSource,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Credential {
    // ! The whole bearer (`kat_…`, or an older `id|hash`): Kick has no refresh token,
    // so this is the entire credential (see `kick::auth::normalize_bearer`).
    pub token: String,
    pub identity: Session,
}

// ! The token stays out of `{:?}`: the log redaction only catches what looks
// like a key.
impl fmt::Debug for Credential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Credential")
            .field("token", &MASKED)
            .field("identity", &self.identity)
            .finish()
    }
}

struct AccountRow {
    id: String,
    login: String,
    display_name: String,
    avatar_url: Option<String>,
    settings: String,
    position: i64,
    created_at: i64,
    nickname: Option<String>,
    avatar_seed: Option<String>,
}

impl AccountRecord {
    pub fn chosen_avatar(&self) -> Option<ChosenAvatar> {
        chosen_avatar(self.avatar_seed.as_deref())
    }
}

// ! A seed of another make, which only a newer version could have written, is no picture.
pub(crate) fn chosen_avatar(seed: Option<&str>) -> Option<ChosenAvatar> {
    ChosenAvatar::new(seed?).ok()
}

impl AccountRow {
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            login: row.get(1)?,
            display_name: row.get(2)?,
            avatar_url: row.get(3)?,
            settings: row.get(4)?,
            position: row.get(5)?,
            created_at: row.get(6)?,
            nickname: row.get(7)?,
            avatar_seed: row.get(8)?,
        })
    }

    fn record(self, source: AccountSource) -> Result<AccountRecord> {
        let settings = serde_json::from_str(&self.settings)
            .map_err(|error| foreign_data("the settings of an account", json_error(&error)))?;
        let created_at = Timestamp::from_second(self.created_at)
            .map_err(|_| foreign_data("the creation date of an account", "out of range"))?;

        Ok(AccountRecord {
            id: self.id,
            login: self.login,
            display_name: self.display_name,
            avatar_url: self.avatar_url,
            nickname: self.nickname,
            avatar_seed: self.avatar_seed,
            settings,
            position: self.position,
            created_at,
            source,
        })
    }
}

fn account_sources(connection: &Connection) -> Result<HashMap<String, AccountSource>> {
    let mut statement = connection
        .prepare("SELECT account_id, source FROM account_source")
        .map_err(|error| foreign_data("the account table", error))?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|error| foreign_data("the account table", error))?;
    let mut sources = HashMap::new();

    for row in rows {
        let (account_id, value) = row.map_err(|error| foreign_data("an account", error))?;

        sources.insert(account_id, AccountSource::parse(&value));
    }

    Ok(sources)
}

impl Store {
    pub fn accounts(&self) -> Result<Vec<AccountRecord>> {
        Ok(self
            .account_records()?
            .into_iter()
            .map(|(account, _)| account)
            .collect())
    }

    // ! Each account with whether its proxy does not open with this settings
    // key: such an account starts paused, and the journal says why once.
    pub fn accounts_with_status(&self) -> Result<Vec<(AccountRecord, bool)>> {
        Ok(self
            .account_records()?
            .into_iter()
            .map(|(account, opened)| (account, !opened.unreadable.is_empty()))
            .collect())
    }

    // ! Each account with what opening its sealed settings found.
    pub(super) fn account_records(&self) -> Result<Vec<(AccountRecord, OpenedFields)>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT id, login, display_name, avatar_url, settings, position, created_at, nickname, avatar_seed FROM account ORDER BY position, created_at",
            )
            .map_err(|error| foreign_data("the account table", error))?;
        let rows = statement
            .query_map([], AccountRow::read)
            .map_err(|error| foreign_data("the account table", error))?;
        let sources = account_sources(&connection)?;
        let mut accounts = Vec::new();

        for row in rows {
            let row = row.map_err(|error| foreign_data("an account", error))?;
            let source = sources.get(&row.id).copied().unwrap_or_default();
            let mut account = row.record(source)?;
            let opened = self.open_account_settings(&mut account.settings);

            accounts.push((account, opened));
        }

        Ok(accounts)
    }

    pub fn creation_rank(&self, id: &str) -> Result<usize> {
        let connection = self.lock();
        let mut statement = connection
            .prepare("SELECT id FROM account ORDER BY created_at, id")
            .map_err(|error| foreign_data("the account table", error))?;
        let ids = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| foreign_data("the account table", error))?;

        for (rank, row) in ids.enumerate() {
            if row.map_err(|error| foreign_data("an account", error))? == id {
                return Ok(rank);
            }
        }

        Ok(0)
    }

    pub fn account(&self, id: &str) -> Result<Option<AccountRecord>> {
        Ok(self.account_with_status(id)?.map(|(account, _)| account))
    }

    // ! Whether this key could not open the account's own proxy: set but
    // unusable, its task must not start on another address.
    pub fn account_with_status(&self, id: &str) -> Result<Option<(AccountRecord, bool)>> {
        let row = self
            .lock()
            .query_row(
                "SELECT id, login, display_name, avatar_url, settings, position, created_at, nickname, avatar_seed FROM account WHERE id = ?1",
                [id],
                AccountRow::read,
            )
            .optional()
            .map_err(|error| foreign_data("an account", error))?;
        let Some(row) = row else {
            return Ok(None);
        };
        let source = self.get_account_source(id)?.unwrap_or_default();
        let mut account = row.record(source)?;
        let opened = self.open_account_settings(&mut account.settings);

        Ok(Some((account, !opened.unreadable.is_empty())))
    }

    // ! Never mine from the real address because the proxy was lost to
    // another settings key: paused in memory, while the sealed proxy stays on
    // disk for when the right key comes back.
    fn open_account_settings(&self, settings: &mut AccountSettings) -> OpenedFields {
        let opened = self.settings_key.open_fields(settings.secrets_mut());

        if !opened.unreadable.is_empty() {
            settings.enabled = false;
        }

        opened
    }

    // ! A sealed field this key cannot open is the only copy of that secret:
    // while the settings written hold it empty (as every read clears it), the
    // one on disk stays, so a pause or any other save never erases it. Nor
    // does the pause that read applied in memory reach the disk: a `false`
    // read that way says nothing of the user's own choice.
    fn kept_unreadable(&self, id: &str, sealed: String) -> Result<String> {
        let stored: Option<String> = self
            .lock()
            .query_row("SELECT settings FROM account WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(mut previous) =
            stored.and_then(|stored| serde_json::from_str::<AccountSettings>(&stored).ok())
        else {
            return Ok(sealed);
        };
        let mut next: AccountSettings = serde_json::from_str(&sealed)?;

        if !self.keep_unreadable(next.secrets_mut(), previous.secrets_mut()) {
            return Ok(sealed);
        }

        if !next.enabled {
            next.enabled = previous.enabled;
        }

        Ok(serde_json::to_string(&next)?)
    }

    fn get_account_source(&self, id: &str) -> Result<Option<AccountSource>> {
        self.lock()
            .query_row(
                "SELECT source FROM account_source WHERE account_id = ?1",
                [id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|error| foreign_data("an account", error))
            .map(|value| value.map(|value| AccountSource::parse(&value)))
    }

    pub fn upsert_account(&self, record: &AccountRecord) -> Result<()> {
        let settings =
            self.kept_unreadable(&record.id, self.sealed_account_settings(&record.settings)?)?;

        write_account(&self.lock(), record, &settings)
    }

    pub fn save_account_nickname(&self, id: &str, nickname: Option<&str>) -> Result<()> {
        self.save_account_column(id, "nickname", nickname)
    }

    pub fn save_account_avatar(&self, id: &str, seed: Option<&str>) -> Result<()> {
        self.save_account_column(id, "avatar_seed", seed)
    }

    fn save_account_column(
        &self,
        id: &str,
        column: &'static str,
        value: Option<&str>,
    ) -> Result<()> {
        let changed = self.lock().execute(
            &format!("UPDATE account SET {column} = ?2 WHERE id = ?1"),
            params![id, value],
        )?;

        if changed == 0 {
            return Err(Error::UnknownAccount(id.to_owned()));
        }

        Ok(())
    }

    // ! The nickname and the picture's seed the user gave the account.
    pub fn account_looks(&self, id: &str) -> Result<(Option<String>, Option<String>)> {
        Ok(self
            .lock()
            .query_row(
                "SELECT nickname, avatar_seed FROM account WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .unwrap_or_default())
    }

    // ! The account's own names and picture as Kick shows them now: the settings stay as saved.
    pub fn save_account_profile(
        &self,
        id: &str,
        login: &str,
        display_name: &str,
        avatar_url: Option<&str>,
    ) -> Result<()> {
        let changed = self.lock().execute(
            "UPDATE account SET login = ?2, display_name = ?3, avatar_url = ?4 WHERE id = ?1",
            params![id, login, display_name, avatar_url],
        )?;

        if changed == 0 {
            return Err(Error::UnknownAccount(id.to_owned()));
        }

        Ok(())
    }

    // ! The account, the way its session came and the session itself in one
    // transaction: a failed write leaves the previous three as they were,
    // never an account without its session.
    pub fn save_signed_in(
        &self,
        record: &AccountRecord,
        credential: &Credential,
        vault: &Vault,
    ) -> Result<()> {
        let settings =
            self.kept_unreadable(&record.id, self.sealed_account_settings(&record.settings)?)?;
        let sealed = seal_credential(&record.id, credential, vault)?;
        let mut connection = self.lock();
        let transaction = connection.transaction()?;

        write_account(&transaction, record, &settings)?;
        write_credential(&transaction, &record.id, &sealed)?;
        transaction.commit()?;

        Ok(())
    }

    pub fn save_account_settings(&self, id: &str, settings: &AccountSettings) -> Result<()> {
        self.save_settings_and_follows(id, settings, None)
    }

    // ! With what the follow sync knows of the list these settings hold: one never goes without
    // the other.
    pub fn save_settings_and_follows(
        &self,
        id: &str,
        settings: &AccountSettings,
        follows: Option<&FollowSyncState>,
    ) -> Result<()> {
        let sealed = self.kept_unreadable(id, self.sealed_account_settings(settings)?)?;
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let changed = transaction.execute(
            "UPDATE account SET settings = ?2 WHERE id = ?1",
            params![id, sealed],
        )?;

        if changed == 0 {
            return Err(Error::UnknownAccount(id.to_owned()));
        }

        if let Some(follows) = follows {
            write_follow_sync(&transaction, id, follows)?;
        }

        transaction.commit()?;

        Ok(())
    }

    pub fn reorder_accounts(&self, ids: &[String]) -> Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;

        for (position, id) in ids.iter().enumerate() {
            transaction.execute(
                "UPDATE account SET position = ?2 WHERE id = ?1",
                params![id, position as i64],
            )?;
        }

        transaction.commit()?;

        Ok(())
    }

    // ! Its predictions go first: with their numbers, they are what a removal in one statement would
    // hold every other account's writes for.
    pub fn delete_account(&self, id: &str) -> Result<()> {
        self.delete_in_batches(SNAPSHOTS_OF_ACCOUNT_SQL, &id, &[])?;
        self.delete_in_batches(PRUNE_ACCOUNT_SQL, &i64::MAX, &[&id])?;
        self.lock()
            .execute("DELETE FROM account WHERE id = ?1", [id])?;
        self.delete_in_batches(
            "DELETE FROM history WHERE id IN (SELECT id FROM history WHERE account_id = ?1 LIMIT ?2)",
            &id,
            &[],
        )?;
        self.delete_in_batches(
            "DELETE FROM request WHERE id IN (SELECT id FROM request WHERE account_id = ?1 LIMIT ?2)",
            &id,
            &[],
        )?;
        self.delete_setting(&crate::miner::account::ready_drops_key(id))?;
        self.delete_setting(&crate::miner::account::gone_channels_key(id))?;
        self.delete_setting(&crate::miner::account::reward_hold_key(id))?;
        self.delete_setting(&miner_kit::channel_breaks::store_key(id))?;
        // ! `account_source` and `credential` are declared `ON DELETE
        // CASCADE` on `account.id`, so this delete removes them too.
        Ok(())
    }

    pub fn save_credential(
        &self,
        account_id: &str,
        credential: &Credential,
        vault: &Vault,
    ) -> Result<()> {
        let sealed = seal_credential(account_id, credential, vault)?;

        write_credential(&self.lock(), account_id, &sealed)
    }

    pub fn load_credential(&self, account_id: &str, vault: &Vault) -> Result<Option<Credential>> {
        let sealed: Option<Sealed> = self
            .lock()
            .query_row(
                "SELECT nonce, ciphertext FROM credential WHERE account_id = ?1",
                [account_id],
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
        let plain = vault.open(credential_row(account_id), &sealed)?;

        Ok(Some(
            serde_json::from_slice(&plain).map_err(|_| Error::InvalidVault)?,
        ))
    }
}

fn seal_credential(account_id: &str, credential: &Credential, vault: &Vault) -> Result<Sealed> {
    let plain = Zeroizing::new(serde_json::to_vec(credential)?);

    Ok(vault.seal(credential_row(account_id), &plain)?)
}

fn write_credential(connection: &Connection, account_id: &str, sealed: &Sealed) -> Result<()> {
    connection.execute(
        "INSERT INTO credential(account_id, nonce, ciphertext) VALUES(?1, ?2, ?3)
         ON CONFLICT(account_id) DO UPDATE SET nonce = excluded.nonce, ciphertext = excluded.ciphertext",
        params![account_id, sealed.nonce, sealed.ciphertext],
    )?;

    Ok(())
}

fn write_account(connection: &Connection, record: &AccountRecord, settings: &str) -> Result<()> {
    connection.execute(
        "INSERT INTO account(id, login, display_name, avatar_url, settings, position, created_at)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET login = excluded.login, display_name = excluded.display_name,
             avatar_url = excluded.avatar_url, settings = excluded.settings, position = excluded.position",
        params![
            record.id,
            record.login,
            record.display_name,
            record.avatar_url,
            settings,
            record.position,
            record.created_at.as_second(),
        ],
    )?;

    // ! Updated on every sign-in: the account shows how its current
    // session was obtained, not how it was first added.
    connection.execute(
        "INSERT INTO account_source(account_id, source) VALUES(?1, ?2)
         ON CONFLICT(account_id) DO UPDATE SET source = excluded.source",
        params![record.id, record.source.as_str()],
    )?;

    Ok(())
}

pub(super) fn credential_row(account_id: &str) -> Row<'_> {
    Row {
        table: "credential",
        column: "credential",
        key: account_id,
    }
}
