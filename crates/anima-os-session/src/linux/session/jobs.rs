//! One list of the long work on this machine: the records of every owner and the system update.
pub(super) mod backups;
pub(super) mod bring_over;

use super::home::{
    readings::percent,
    shape::{Job, JobState, Jobs, MOST_JOBS, Scope},
    updates,
};
use crate::linux::{
    Error, Result,
    bring_over::{INSTALLED, status as bring_status},
};
use anima_os_jobs::{Folders, Name, Row, Source, State, Unit, Unreadable};
use bring_over::BroughtOver;
use serde::Serialize;
use serde_json::Value;
use std::{fs, io, path::Path, time::Duration};

const RECORDS: &str = "/persist/anima-jobs";
const VOLATILE: &str = "/run/anima-jobs";
const LIMIT: Duration = Duration::from_secs(6);
const BRING_SECONDS: u64 = 5;

#[derive(Serialize)]
struct List {
    schema: u8,
    #[serde(flatten)]
    jobs: Jobs,
    /// Records that cannot be trusted, by owner. The list is not complete while there are some.
    unreadable: Vec<Unreadable>,
}

pub(super) async fn read(args: &Value) -> Result<Value> {
    if !args.as_object().is_some_and(serde_json::Map::is_empty) {
        return Err(Error::Refused("Invalid job list request."));
    }
    let (rows, status, brought) = tokio::join!(records(), updates::status(), brought_over());
    let (jobs, unreadable) = list(rows?, status.ok().as_ref(), &brought);
    Ok(serde_json::to_value(List {
        schema: 1,
        jobs,
        unreadable,
    })?)
}

pub(super) async fn records() -> Result<Vec<Row>> {
    rows_of(sources).await
}

/// The bring-over work, or that it could not be read, within a limit of its own.
pub(super) async fn brought_over() -> BroughtOver {
    BroughtOver::of(bring_status(&INSTALLED, BRING_SECONDS).await)
}

/// The records of the owners that `find` names. It gets the folder of all records.
async fn rows_of(find: fn(&Path) -> io::Result<Vec<Source>>) -> Result<Vec<Row>> {
    let read = tokio::task::spawn_blocking(move || {
        let folders = Folders {
            records: RECORDS.into(),
            volatile: VOLATILE.into(),
        };
        let sources = find(&folders.records)?;
        Ok::<_, io::Error>(anima_os_jobs::read(&folders, &sources))
    });
    match tokio::time::timeout(LIMIT, read).await {
        Ok(Ok(Ok(rows))) => Ok(rows),
        _ => Err(Error::Refused("The job list is unavailable.")),
    }
}

/// Every owner that has a folder. Only root can make one, and the reader accepts only the files of
/// root in it.
fn sources(records: &Path) -> io::Result<Vec<Source>> {
    let folders = match fs::read_dir(records) {
        Ok(folders) => folders,
        // No program has recorded work yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    folders
        .map(|folder| {
            let owner = Name::try_from(&*folder?.file_name().to_string_lossy())
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
            Ok(Source { owner, uid: 0 })
        })
        .collect()
}

/// `update` is the answer of the updater, or `None` when it could not be read.
pub(super) fn list(
    rows: Vec<Row>,
    update: Option<&Value>,
    brought: &BroughtOver,
) -> (Jobs, Vec<Unreadable>) {
    let mut jobs: Vec<_> = update.and_then(updates::job).into_iter().collect();
    jobs.extend_from_slice(brought.jobs());
    let mut unreadable = Vec::new();
    for row in rows.into_iter().filter(|row| !brought.stands_for(row)) {
        match row {
            Row::Job(job) if job.active => {
                jobs.extend(shown(&job).map(|row| bring_over::unnamed(&job, row)));
            }
            Row::Job(_) => {}
            Row::Unreadable(row) => unreadable.push(row),
        }
    }
    jobs.sort_by(|a, b| a.since.cmp(&b.since).then_with(|| a.id.cmp(&b.id)));
    let total = jobs.len();
    let (mut active, mut attention): (Vec<_>, Vec<_>) = jobs
        .into_iter()
        .partition(|job| matches!(job.state, JobState::Queued | JobState::Running));
    // Running work never hides work that needs a person.
    attention.truncate(MOST_JOBS);
    active.truncate(MOST_JOBS - attention.len());
    let more = total - active.len() - attention.len();
    let complete = update.is_some() && brought.whole() && unreadable.is_empty();
    (
        Jobs {
            active,
            attention,
            more,
            scope: Scope::Machine,
            complete,
        },
        unreadable,
    )
}

fn shown(job: &anima_os_jobs::Job) -> Option<Job> {
    let record = &job.record;
    let state = match record.state {
        State::Queued => JobState::Queued,
        State::Running => JobState::Running,
        State::Waiting => JobState::Waiting,
        State::Failed => JobState::Failed,
        State::Interrupted => JobState::Interrupted,
        State::Succeeded | State::Cancelled => return None,
    };
    let progress = job.progress.as_ref();
    Some(Job {
        id: record.id.to_string(),
        kind: record.kind.as_str().to_owned(),
        subject: Some(record.subject.as_str().to_owned()),
        state,
        step: record.step.as_ref().map(|step| step.as_str().to_owned()),
        percent: progress.and_then(|progress| match (progress.total, progress.unit) {
            (Some(total), _) => percent(progress.done, total),
            (None, Unit::Percent) => percent(progress.done, 100),
            (None, Unit::Bytes | Unit::Files | Unit::Things) => None,
        }),
        since: Some(record.created_at),
    })
}

#[cfg(test)]
mod tests;
