use miner_kit::account::link::{LinkStore, TOKENS_ROW};
use miner_kit::store::{Settings, StoreError};
use miner_kit::vault::{Sealed, Unreadable, Vault};
use rusqlite::{params, Connection, OptionalExtension};

use super::Store;
use crate::error::Result;

const READ: &str = "SELECT nonce, ciphertext FROM account_token WHERE id = 1";

fn read(connection: &Connection) -> Result<Option<Sealed>> {
    Ok(connection
        .query_row(READ, [], |row| {
            Ok(Sealed {
                nonce: row.get(0)?,
                ciphertext: row.get(1)?,
            })
        })
        .optional()?)
}

fn write(connection: &Connection, sealed: &Sealed) -> Result<()> {
    connection.execute(
        "INSERT INTO account_token(id, nonce, ciphertext) VALUES(1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET nonce = excluded.nonce, ciphertext = excluded.ciphertext",
        params![sealed.nonce, sealed.ciphertext],
    )?;

    Ok(())
}

// ! Inside the rekey's own transaction, beside the account credentials.
pub(super) fn reseal(
    connection: &Connection,
    current: &Vault,
    next: &Vault,
    unreadable: Unreadable,
) -> Result<()> {
    let Some(sealed) = read(connection)? else {
        return Ok(());
    };

    match miner_kit::vault::reseal(current, next, TOKENS_ROW, &sealed, unreadable)? {
        Some(resealed) => write(connection, &resealed),
        None => Ok(()),
    }
}

// ! One sealed row holds the whole kick-alerts.com token pair: a refresh
// token works once, so the pair is always replaced in one write.
impl LinkStore for Store {
    fn sealed_tokens(&self) -> std::result::Result<Option<Sealed>, StoreError> {
        Ok(read(&self.lock())?)
    }

    fn save_sealed_tokens(&self, sealed: &Sealed) -> std::result::Result<(), StoreError> {
        Ok(write(&self.lock(), sealed)?)
    }

    fn clear_tokens(&self) -> std::result::Result<(), StoreError> {
        self.lock().execute("DELETE FROM account_token", [])?;

        Ok(())
    }
}

impl Settings for Store {
    fn setting(&self, key: &str) -> std::result::Result<Option<String>, StoreError> {
        Ok(self.get_setting(key)?)
    }

    fn set_setting(&self, key: &str, value: &str) -> std::result::Result<(), StoreError> {
        Ok(Store::set_setting(self, key, value)?)
    }

    fn delete_setting(&self, key: &str) -> std::result::Result<(), StoreError> {
        Ok(Store::delete_setting(self, key)?)
    }
}
