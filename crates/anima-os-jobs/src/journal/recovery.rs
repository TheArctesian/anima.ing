//! Work whose program ended before the work did.
use super::Journal;
use crate::{AfterRestart, Record, Result, State};
use uuid::Uuid;

/// Interrupted work, and what its owner may do with it.
#[derive(Clone, Debug)]
pub struct Recovery {
    pub record: Record,
    pub action: AfterRestart,
}

impl Journal {
    /// Mark work whose worker is gone as interrupted, and return all interrupted work. An owner
    /// calls this when it starts, before it adds or starts any job: work that waits for its start
    /// has lost the program that would do that.
    ///
    /// # Errors
    /// A folder cannot be read or a record cannot be saved.
    pub fn recover(&self, now: u64) -> Result<Vec<Recovery>> {
        {
            let _lock = self.lock()?;
            self.tidy(now)?;
        }
        let mut found = Vec::new();
        for mut record in self.list()? {
            if unfinished(&record) {
                record = self.mark_lost(record.id, now)?;
            }
            if record.state == State::Interrupted && record.cleared_at.is_none() {
                found.push(Recovery {
                    action: record.after_restart,
                    record,
                });
            }
        }
        Ok(found)
    }

    /// It takes the lock for one job only, so that recovery does not hold up other programs.
    fn mark_lost(&self, id: Uuid, now: u64) -> Result<Record> {
        let _lock = self.lock()?;
        let held = self.worker_holds(id)?;
        let mut record = self.load(id)?;
        if held || !unfinished(&record) {
            return Ok(record);
        }
        record.state = State::Interrupted;
        self.save(record, now)
    }
}

fn unfinished(record: &Record) -> bool {
    matches!(record.state, State::Queued | State::Running)
}
