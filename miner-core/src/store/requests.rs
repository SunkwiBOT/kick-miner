use jiff::Timestamp;

use super::Store;
use crate::error::Result;

impl Store {
    pub fn prune_requests(&self, cutoff: Timestamp) -> Result<usize> {
        self.delete_in_batches(
            "DELETE FROM request WHERE id IN (SELECT id FROM request WHERE at < ?1 LIMIT ?2)",
            &cutoff.as_millisecond(),
            &[],
        )
    }
}
