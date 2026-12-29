//! One list from the folders of all owners. It changes nothing.
use crate::{
    Error, Folders, Name, Progress, Record, State,
    folder::Folder,
    journal::{LOCK, load, record_id, record_name, worker_lock_name},
    record::{FILE_LIMIT, SavedProgress},
    replace::TEMPORARY_EXTENSION,
};
use serde::Serialize;
use std::{cmp::Reverse, io, path::Path};
use uuid::Uuid;

/// More files than an honest owner can have.
const FILES_LIMIT: usize = 1024;

/// An owner, and the user that its programs run as.
#[derive(Clone, Debug)]
pub struct Source {
    pub owner: Name,
    pub uid: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "row", rename_all = "kebab-case")]
pub enum Row {
    Job(Box<Job>),
    Unreadable(Unreadable),
}

/// A job as it is now: work without a worker is `interrupted`, also before its owner saves that.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    #[serde(flatten)]
    pub record: Record,
    pub active: bool,
    pub progress: Option<Progress>,
}

/// One file or folder that cannot be trusted. Without an id, a person cannot dismiss it.
#[derive(Clone, Debug, Serialize)]
pub struct Unreadable {
    pub owner: Name,
    pub id: Option<Uuid>,
}

/// The jobs of all `sources`, newest first, then what could not be read. An owner that has never
/// made a job adds nothing.
#[must_use]
pub fn read(folders: &Folders, sources: &[Source]) -> Vec<Row> {
    let mut rows: Vec<_> = sources
        .iter()
        .flat_map(|source| read_owner(folders, source))
        .collect();
    rows.sort_by_key(|row| match row {
        Row::Job(job) => (false, Reverse(job.record.created_at), job.record.id),
        Row::Unreadable(row) => (true, Reverse(0), row.id.unwrap_or_default()),
    });
    rows
}

fn read_owner(folders: &Folders, source: &Source) -> Vec<Row> {
    let unreadable = |id| {
        Row::Unreadable(Unreadable {
            owner: source.owner.clone(),
            id,
        })
    };
    let records = match open(&folders.records, source) {
        Ok(Some(folder)) => folder,
        Ok(None) => return Vec::new(),
        Err(_) => return vec![unreadable(None)],
    };
    let Ok((names, more)) = records.names(FILES_LIMIT) else {
        return vec![unreadable(None)];
    };
    let volatile = open(&folders.volatile, source);
    let mut rows = Vec::new();
    for name in names.iter().filter(|name| !expected(name)) {
        let id = record_id(name);
        match id.map_or(Err(Error::Damaged), |id| {
            job(&records, &volatile, source, id)
        }) {
            Ok(job) => rows.push(Row::Job(Box::new(job))),
            // The owner removed the record after the names were read.
            Err(Error::NotFound) => {}
            Err(_) => rows.push(unreadable(id)),
        }
    }
    if more {
        rows.push(unreadable(None));
    }
    rows
}

fn job(
    records: &Folder,
    volatile: &io::Result<Option<Folder>>,
    source: &Source,
    id: Uuid,
) -> Result<Job, Error> {
    let mut record = load(records, &source.owner, id)?;
    let mut progress = None;
    if record.state == State::Running {
        let volatile = volatile.as_ref().map_err(|_| Error::Damaged)?;
        let worker = match volatile {
            Some(folder) => folder.held(&worker_lock_name(id))?.then_some(folder),
            None => None,
        };
        // The job may have finished between the first read and the look at the lock.
        let seen = record.revision;
        record = load(records, &source.owner, id)?;
        if record.state == State::Running {
            match worker {
                Some(folder) => progress = saved_progress(folder, &record),
                None if record.revision == seen => record.state = State::Interrupted,
                None => {}
            }
        }
    }
    Ok(Job {
        active: record.active(),
        record,
        progress,
    })
}

/// Progress that cannot be read is unknown. The job itself is still good.
fn saved_progress(folder: &Folder, record: &Record) -> Option<Progress> {
    let bytes = folder.read(&record_name(record.id), FILE_LIMIT).ok()?;
    let saved: SavedProgress = serde_json::from_slice(&bytes).ok()?;
    saved.of(record)
}

fn open(parent: &Path, source: &Source) -> io::Result<Option<Folder>> {
    match Folder::open(&parent.join(source.owner.as_str()), source.uid) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        other => other.map(Some),
    }
}

/// Files that belong beside the records: the lock, and a write that is not finished.
fn expected(name: &str) -> bool {
    name == LOCK
        || Path::new(name)
            .extension()
            .is_some_and(|extension| extension == TEMPORARY_EXTENSION)
}
