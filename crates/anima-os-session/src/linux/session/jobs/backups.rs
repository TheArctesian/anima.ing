//! The work of the backup program for the Backups page, as the program records it.
use super::rows_of;
use crate::linux::{Error, Result};
use anima_os_jobs::{Job, Name, Row, Source, State};
use serde::Serialize;
use serde_json::Value;
use std::{cmp::Reverse, io, path::Path, time::SystemTime};

const OWNER: &str = "backup";
const RESTORE: &str = "backup-restore";
const MOST: usize = 32;
/// The page tells this long where restored files went.
const RESTORE_SHOWN: u64 = 7 * 24 * 60 * 60;

#[derive(Serialize)]
struct Work {
    schema: u8,
    jobs: Vec<Job>,
    /// False when a record could not be read or did not fit.
    complete: bool,
}

pub(in crate::linux::session) async fn read(args: &Value) -> Result<Value> {
    if !args.as_object().is_some_and(serde_json::Map::is_empty) {
        return Err(Error::Refused("Invalid job list request."));
    }
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|_| Error::Refused("The clock of this computer is not set."))?;
    let rows = rows_of(owner).await?;
    Ok(serde_json::to_value(work(rows, now.as_secs()))?)
}

fn owner(_: &Path) -> io::Result<Vec<Source>> {
    let owner = Name::try_from(OWNER).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    Ok(vec![Source { owner, uid: 0 }])
}

fn work(rows: Vec<Row>, now: u64) -> Work {
    let mut complete = true;
    let mut jobs = Vec::new();
    for row in rows {
        match row {
            Row::Job(job) if shown(&job, now) => jobs.push(*job),
            Row::Job(_) => {}
            Row::Unreadable(_) => complete = false,
        }
    }
    // Work that can be cancelled is never cut for work that has ended.
    jobs.sort_by_key(|job| (rank(job.record.state), Reverse(job.record.updated_at)));
    complete &= jobs.len() <= MOST;
    jobs.truncate(MOST);
    Work {
        schema: 1,
        jobs,
        complete,
    }
}

fn shown(job: &Job, now: u64) -> bool {
    let record = &job.record;
    let restored = record.kind.as_str() == RESTORE
        && record.state == State::Succeeded
        && record.cleared_at.is_none()
        && now.saturating_sub(record.updated_at) < RESTORE_SHOWN;
    job.active || restored
}

const fn rank(state: State) -> u8 {
    match state {
        State::Queued | State::Running | State::Waiting => 0,
        State::Failed | State::Interrupted => 1,
        State::Succeeded | State::Cancelled => 2,
    }
}

#[cfg(test)]
mod tests;
