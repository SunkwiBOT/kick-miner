use jiff::Timestamp;
use rusqlite::params;

use super::{foreign_data, Store};
use crate::api::ReachedMilestone;
use crate::config::MilestoneKind;
use crate::error::Result;

fn kind_name(kind: MilestoneKind) -> &'static str {
    match kind {
        MilestoneKind::Points => "POINTS",
    }
}

fn kind_of(name: &str) -> Option<MilestoneKind> {
    match name {
        "POINTS" => Some(MilestoneKind::Points),
        _ => None,
    }
}

impl Store {
    // ! Every milestone the account reached, by streamer login.
    pub fn reached_milestones(&self, account_id: &str) -> Result<Vec<(String, ReachedMilestone)>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare(
                "SELECT login, kind, value, reached_at FROM streamer_milestone WHERE account_id = ?1",
            )
            .map_err(|error| foreign_data("the milestones table", error))?;
        let rows = statement.query_map([account_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        let mut reached = Vec::new();

        for row in rows {
            let (login, kind, value, at) = row?;
            // ! A kind this version does not know is left in the table, unread.
            let Some(kind) = kind_of(&kind) else {
                continue;
            };
            let reached_at = Timestamp::from_millisecond(at)
                .map_err(|_| foreign_data("a milestone date", "out of range"))?;

            reached.push((
                login,
                ReachedMilestone {
                    kind,
                    value,
                    reached_at,
                },
            ));
        }

        Ok(reached)
    }

    pub fn record_milestone(
        &self,
        account_id: &str,
        login: &str,
        reached: &ReachedMilestone,
    ) -> Result<()> {
        self.lock().execute(
            "INSERT OR IGNORE INTO streamer_milestone(account_id, login, kind, value, reached_at)
             VALUES(?1, ?2, ?3, ?4, ?5)",
            params![
                account_id,
                login,
                kind_name(reached.kind),
                reached.value,
                reached.reached_at.as_millisecond()
            ],
        )?;

        Ok(())
    }

    pub fn forget_milestone(
        &self,
        account_id: &str,
        login: &str,
        kind: MilestoneKind,
        value: u32,
    ) -> Result<()> {
        self.lock().execute(
            "DELETE FROM streamer_milestone
             WHERE account_id = ?1 AND login = ?2 AND kind = ?3 AND value = ?4",
            params![account_id, login, kind_name(kind), value],
        )?;

        Ok(())
    }
}
