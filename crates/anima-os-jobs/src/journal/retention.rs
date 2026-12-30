//! Which finished jobs stay, and which failures are out of date.
use super::{Journal, record_id, worker_lock_name};
use crate::{
    AfterRestart, Record, Result, State,
    replace::{TEMPORARY_EXTENSION, remove},
};
use std::{fs, io, path::Path};

const FINISHED_SECONDS: u64 = 7 * 24 * 3600;
const FINISHED_LIMIT: usize = 256;
const OPEN_LIMIT: usize = 128;
/// Work that nobody asked for leaves this much of the limit free.
const FOR_A_PERSON: usize = 16;
/// Every record, a leftover for each of them, and the lock.
pub(crate) const FOLDER_LIMIT: usize = 2 * (FINISHED_LIMIT + OPEN_LIMIT) + 1;

/// Who wants new work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartedBy {
    Person,
    /// It leaves room for work that a person starts.
    Schedule,
}

impl StartedBy {
    pub(super) const fn limit(self) -> usize {
        match self {
            Self::Person => OPEN_LIMIT,
            Self::Schedule => OPEN_LIMIT - FOR_A_PERSON,
        }
    }
}

impl Journal {
    /// Records that cannot be read count too, so that damage cannot make the folder grow.
    pub(super) fn open_jobs(&self) -> Result<usize> {
        let finished = self.list()?.iter().filter(|r| !r.active()).count();
        let (names, more) = self.folder()?.names(FOLDER_LIMIT)?;
        let all = names
            .iter()
            .filter(|name| record_id(name).is_some())
            .count();
        Ok(if more {
            OPEN_LIMIT
        } else {
            all.saturating_sub(finished)
        })
    }

    /// Take the oldest failures off the list, as many as one more job needs.
    pub(super) fn make_room(&self, by: StartedBy, now: u64) -> Result<()> {
        let excess = (self.open_jobs()? + 1).saturating_sub(by.limit());
        let failures = self.list()?.into_iter().filter(needs_new_request);
        for record in failures.take(excess) {
            self.clear(record, now)?;
        }
        Ok(())
    }

    /// A finished success proves that earlier failures of the same work are fixed, and a new try
    /// takes their place.
    pub(super) fn clear_failures_of(&self, newer: &Record, now: u64) -> Result<()> {
        for record in self.list()? {
            if record.same_work(newer) && needs_new_request(&record) {
                self.clear(record, now)?;
            }
        }
        Ok(())
    }

    fn clear(&self, mut record: Record, now: u64) -> Result<Record> {
        record.cleared_at = Some(now);
        self.save(record, now)
    }

    /// Remove finished jobs that are old or too many, and what interrupted writes left behind.
    pub(super) fn tidy(&self, now: u64) -> Result<()> {
        self.remove_leftovers()?;
        let records = self.list()?;
        let fixed = |record: &Record| {
            records.iter().any(|success| {
                success.state == State::Succeeded
                    && success.same_work(record)
                    // Within one second the order is not known, so the failure stays.
                    && record.updated_at < success.updated_at
            })
        };
        let mut finished = Vec::new();
        for record in &records {
            if !record.active() {
                finished.push(record.clone());
            } else if needs_new_request(record) && fixed(record) {
                finished.push(self.clear(record.clone(), now)?);
            }
        }
        finished.sort_by_key(|record| (record.updated_at, record.id));
        let excess = finished.len().saturating_sub(FINISHED_LIMIT);
        for (index, record) in finished.iter().enumerate() {
            if index < excess || now.saturating_sub(record.updated_at) > FINISHED_SECONDS {
                self.forget(record)?;
            }
        }
        Ok(())
    }

    fn forget(&self, record: &Record) -> Result<()> {
        remove(&self.record_path(record.id))?;
        for path in [
            self.progress_path(record.id),
            self.volatile.join(worker_lock_name(record.id)),
        ] {
            absent(fs::remove_file(path))?;
        }
        Ok(())
    }

    fn remove_leftovers(&self) -> Result<()> {
        let (names, _) = self.folder()?.names(FOLDER_LIMIT)?;
        for name in names {
            let path = self.records.join(&name);
            let leftover = Path::new(&name)
                .extension()
                .is_some_and(|extension| extension == TEMPORARY_EXTENSION);
            if leftover && fs::symlink_metadata(&path).is_ok_and(|found| found.is_file()) {
                absent(fs::remove_file(path))?;
            }
        }
        Ok(())
    }
}

/// The job cannot go on by itself, so only other work can finish what it began.
fn needs_new_request(record: &Record) -> bool {
    record.cleared_at.is_none()
        && match record.state {
            State::Failed => true,
            State::Interrupted => record.after_restart == AfterRestart::None,
            _ => false,
        }
}

fn absent(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
