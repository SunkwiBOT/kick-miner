use std::collections::HashMap;

use miner_kit::follow_sync::FollowSyncState;
use rusqlite::{params, Connection};

use super::{foreign_data, json_error, Store};
use crate::error::Result;

impl Store {
    // ! What the follow sync knows of each account's channel list, by account id.
    pub fn follow_syncs(&self) -> Result<HashMap<String, FollowSyncState>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare("SELECT account_id, state FROM follow_sync")
            .map_err(|error| foreign_data("the followed channels", error))?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut states = HashMap::new();

        for row in rows {
            let (account_id, state) = row?;
            let state = serde_json::from_str(&state)
                .map_err(|error| foreign_data("the followed channels", json_error(&error)))?;

            states.insert(account_id, state);
        }

        Ok(states)
    }

    pub fn save_follow_sync(&self, account_id: &str, state: &FollowSyncState) -> Result<()> {
        write_follow_sync(&self.lock(), account_id, state)
    }
}

pub(super) fn write_follow_sync(
    connection: &Connection,
    account_id: &str,
    state: &FollowSyncState,
) -> Result<()> {
    connection.execute(
        "INSERT INTO follow_sync(account_id, state) VALUES(?1, ?2)
         ON CONFLICT(account_id) DO UPDATE SET state = excluded.state",
        params![account_id, serde_json::to_string(state)?],
    )?;

    Ok(())
}
