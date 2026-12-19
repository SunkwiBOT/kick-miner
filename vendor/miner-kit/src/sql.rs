use std::sync::MutexGuard;

use rusqlite::Connection;

use crate::vault::VaultError;

// ! The app's own database: each kit module that keeps rows in it names the
// tables it expects.
pub trait Database: Send + Sync + 'static {
    fn connection(&self) -> MutexGuard<'_, Connection>;
}

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    // ! Says where and how the data broke, never the stored value.
    #[error("{what} unreadable ({detail})")]
    Unreadable { what: &'static str, detail: String },
    #[error(transparent)]
    Vault(#[from] VaultError),
}

pub(crate) fn unreadable(what: &'static str, detail: impl std::fmt::Display) -> DatabaseError {
    DatabaseError::Unreadable {
        what,
        detail: detail.to_string(),
    }
}

// ! Account ids are client-supplied: never inlined into the SQL text, each
// gets its own numbered placeholder bound by `bind()`.
pub struct AccountIds<'a> {
    ids: &'a [String],
    keys: Vec<String>,
}

impl<'a> AccountIds<'a> {
    pub fn new(ids: &'a [String]) -> Self {
        let keys = (0..ids.len()).map(|i| format!(":account{i}")).collect();

        Self { ids, keys }
    }

    // ! `table` is the column's prefix (`"e."`), empty for an unaliased one.
    pub fn condition(&self, table: &str) -> String {
        if self.ids.is_empty() {
            return "0".to_owned();
        }

        format!("{table}account_id IN ({})", self.keys.join(", "))
    }

    pub fn bind<'b>(&'b self, named: &mut Vec<(&'b str, &'b dyn rusqlite::ToSql)>) {
        for (key, id) in self.keys.iter().zip(self.ids) {
            named.push((key.as_str(), id));
        }
    }
}
