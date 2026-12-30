mod recovery;
mod retention;

use crate::{
    AfterRestart, Draft, Error, Folders, Name, Record, Result, State, Worker,
    folder::{Folder, lock, wait_for_lock},
    record::FILE_LIMIT,
    replace::{Keep, remove, replace},
};
pub use recovery::Recovery;
use retention::FOLDER_LIMIT;
pub use retention::StartedBy;
use rustix::process::geteuid;
use std::{
    fs::{DirBuilder, File},
    io,
    os::unix::fs::DirBuilderExt as _,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(crate) const LOCK: &str = "lock";

/// The answer to a request for work.
#[derive(Debug)]
pub enum Begun {
    New(Worker),
    /// The same request came before, and its work was started then.
    Present(Record),
}

/// The jobs of one owner. Several programs of the owner may open the same journal: each change
/// takes the lock of the journal, reads the record again and saves it before it returns.
///
/// `now` is the time in seconds since 1970.
#[derive(Clone, Debug)]
pub struct Journal {
    owner: Name,
    records: PathBuf,
    volatile: PathBuf,
}

impl Journal {
    /// Open the two folders of `owner`, and make them when they are absent.
    ///
    /// # Errors
    /// A folder is a link, or another user can write to it.
    pub fn open(folders: &Folders, owner: Name) -> Result<Self> {
        let journal = Self {
            records: folders.records.join(owner.as_str()),
            volatile: folders.volatile.join(owner.as_str()),
            owner,
        };
        for folder in [&journal.records, &journal.volatile] {
            make(folder)?;
        }
        Ok(journal)
    }

    /// Add new work. The same request again gives the job it made the first time.
    ///
    /// # Errors
    /// `Conflict`: the id belongs to other work. `Full`: too many jobs are open.
    pub fn create(&self, draft: Draft, now: u64) -> Result<Record> {
        let _lock = self.lock()?;
        let record = Record::queued(draft, self.owner.clone(), now);
        if let Some(present) = self.present(&record)? {
            return Ok(present);
        }
        self.admit(StartedBy::Person, now)?;
        self.save(record, now)
    }

    /// Add new work and start it, as one change: no other program and no power loss can come
    /// between the two. It is a new try of all earlier work of the same kind on the same subject,
    /// so their failures leave the list of current work. When the list is still full, the oldest
    /// failures of other work leave it too, so that failures alone never refuse new work.
    ///
    /// # Errors
    /// `Conflict`: the id belongs to other work. `Full`: too many jobs are open that did not fail.
    /// `Busy`: another program changes the list. Nothing was started then.
    pub fn begin(&self, draft: Draft, by: StartedBy, now: u64) -> Result<Begun> {
        let new = Record::queued(draft, self.owner.clone(), now);
        let started = |present: &Record| present.state != State::Queued;
        if let Some(present) = self.present(&new)?.filter(started) {
            return Ok(Begun::Present(present));
        }
        let Some(held) = lock(&self.worker_lock(new.id))? else {
            // The program that has it adds the record in a moment, or did so already.
            let present = self.present(&new)?;
            return present.map(Begun::Present).ok_or(Error::Busy);
        };
        let _lock = self.lock()?;
        let mut record = match self.present(&new)? {
            Some(present) if started(&present) => return Ok(Begun::Present(present)),
            Some(queued) => queued,
            None => {
                self.clear_failures_of(&new, now)?;
                self.make_room(by, now)?;
                self.admit(by, now)?;
                new
            }
        };
        record.state = State::Running;
        let record = self.save(record, now)?;
        Ok(Begun::New(Worker::new(self.clone(), record, held)))
    }

    /// The record of the same request, when it came before.
    fn present(&self, record: &Record) -> Result<Option<Record>> {
        match self.load(record.id) {
            Ok(present) if present.same_work(record) => Ok(Some(present)),
            Ok(_) => Err(Error::Conflict),
            Err(Error::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn admit(&self, by: StartedBy, now: u64) -> Result<()> {
        self.tidy(now)?;
        if self.open_jobs()? >= by.limit() {
            return Err(Error::Full);
        }
        Ok(())
    }

    /// # Errors
    /// The job is absent or its record is damaged.
    pub fn get(&self, id: Uuid) -> Result<Record> {
        self.load(id)
    }

    /// Every job whose record can be read, oldest first. The reader reports the others.
    ///
    /// # Errors
    /// The folder cannot be read.
    pub fn list(&self) -> Result<Vec<Record>> {
        let (names, _) = self.folder()?.names(FOLDER_LIMIT)?;
        let mut records: Vec<_> = names
            .iter()
            .filter_map(|name| record_id(name))
            .filter_map(|id| self.load(id).ok())
            .collect();
        records.sort_by_key(|record| (record.created_at, record.id));
        Ok(records)
    }

    /// Start or go on with the work of a job. The job is `running` for as long as the worker
    /// exists.
    ///
    /// # Errors
    /// `Busy`: another worker has the job. `NotAllowed`: the job is finished or dismissed, needs
    /// [`Self::recover`] first, or may not go on after an interruption.
    pub fn start(&self, id: Uuid, now: u64) -> Result<Worker> {
        self.load(id)?;
        let held = lock(&self.worker_lock(id))?.ok_or(Error::Busy)?;
        let record = self.change(id, now, |record| {
            let may_start = match record.state {
                State::Queued | State::Waiting => true,
                State::Interrupted => record.after_restart != AfterRestart::None,
                _ => false,
            };
            if !may_start || record.cleared_at.is_some() {
                return Err(Error::NotAllowed(record.state));
            }
            record.state = State::Running;
            Ok(())
        })?;
        Ok(Worker::new(self.clone(), record, held))
    }

    /// Ask for the end of a job. A queued job is cancelled at once. For other jobs this only
    /// records the wish, because the worker must stop in a safe place and clean up.
    ///
    /// # Errors
    /// `NotAllowed`: the job is finished, or its present step cannot stop.
    pub fn request_cancel(&self, id: Uuid, now: u64) -> Result<Record> {
        let _lock = self.lock()?;
        let mut record = self.load(id)?;
        if !record.active() || record.state == State::Failed || !record.can_cancel {
            return Err(Error::NotAllowed(record.state));
        }
        if record.state == State::Queued && !self.worker_holds(id)? {
            record.state = State::Cancelled;
        }
        record.cancel_requested = true;
        self.save(record, now)
    }

    /// Take a job that needs a person off the list. A record that cannot be read is removed.
    ///
    /// # Errors
    /// `Busy`: a worker has the job. `NotAllowed`: the job does not wait for a person.
    pub fn dismiss(&self, id: Uuid, now: u64) -> Result<()> {
        let _lock = self.lock()?;
        let loaded = self.load(id);
        if matches!(loaded, Err(Error::NotFound)) {
            return Err(Error::NotFound);
        }
        if self.worker_holds(id)? {
            return Err(Error::Busy);
        }
        let mut record = match loaded {
            Err(Error::Damaged) => return Ok(remove(&self.record_path(id))?),
            other => other?,
        };
        if !record.active() || record.state == State::Queued {
            return Err(Error::NotAllowed(record.state));
        }
        if record.state == State::Running {
            record.state = State::Interrupted;
        }
        record.cleared_at = Some(now);
        self.save(record, now)?;
        Ok(())
    }

    pub(crate) fn change(
        &self,
        id: Uuid,
        now: u64,
        edit: impl FnOnce(&mut Record) -> Result<()>,
    ) -> Result<Record> {
        let _lock = self.lock()?;
        self.edit(id, now, edit)
    }

    /// Save the end of a job. Finished work must not be lost because another program is slow, so
    /// this waits for the lock without a limit.
    pub(crate) fn finish(
        &self,
        id: Uuid,
        now: u64,
        edit: impl FnOnce(&mut Record) -> Result<()>,
    ) -> Result<Record> {
        let _lock = wait_for_lock(&self.records.join(LOCK))?;
        let record = self.edit(id, now, edit)?;
        if record.state == State::Succeeded {
            // The success is saved. The next change repeats this when it does not finish now.
            let _ = self
                .clear_failures_of(&record, now)
                .and_then(|()| self.tidy(now));
        }
        Ok(record)
    }

    fn edit(
        &self,
        id: Uuid,
        now: u64,
        edit: impl FnOnce(&mut Record) -> Result<()>,
    ) -> Result<Record> {
        let mut record = self.load(id)?;
        edit(&mut record)?;
        self.save(record, now)
    }

    pub(crate) fn progress_path(&self, id: Uuid) -> PathBuf {
        self.volatile.join(record_name(id))
    }

    fn save(&self, mut record: Record, now: u64) -> Result<Record> {
        record.revision = record.revision.checked_add(1).ok_or(Error::Damaged)?;
        record.updated_at = now;
        let bytes = serde_json::to_vec(&record).map_err(io::Error::from)?;
        replace(&self.record_path(record.id), &bytes, Keep::AfterPowerLoss)?;
        Ok(record)
    }

    fn load(&self, id: Uuid) -> Result<Record> {
        load(&self.folder()?, &self.owner, id)
    }

    fn folder(&self) -> Result<Folder> {
        Ok(Folder::open(&self.records, geteuid().as_raw())?)
    }

    fn worker_holds(&self, id: Uuid) -> Result<bool> {
        let folder = Folder::open(&self.volatile, geteuid().as_raw())?;
        Ok(folder.held(&worker_lock_name(id))?)
    }

    fn lock(&self) -> Result<File> {
        lock(&self.records.join(LOCK))?.ok_or(Error::Busy)
    }

    fn record_path(&self, id: Uuid) -> PathBuf {
        self.records.join(record_name(id))
    }

    fn worker_lock(&self, id: Uuid) -> PathBuf {
        self.volatile.join(worker_lock_name(id))
    }
}

pub(crate) fn load(folder: &Folder, owner: &Name, id: Uuid) -> Result<Record> {
    let bytes = match folder.read(&record_name(id), FILE_LIMIT) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(Error::NotFound),
        other => other.map_err(|_| Error::Damaged)?,
    };
    let record: Record = serde_json::from_slice(&bytes).map_err(|_| Error::Damaged)?;
    if record.valid() && record.id == id && record.owner == *owner {
        Ok(record)
    } else {
        Err(Error::Damaged)
    }
}

pub(crate) fn record_name(id: Uuid) -> String {
    format!("{id}.json")
}

/// The id of a file that has exactly the name of a record.
pub(crate) fn record_id(name: &str) -> Option<Uuid> {
    let id = Uuid::try_parse(name.strip_suffix(".json")?).ok()?;
    (record_name(id) == name).then_some(id)
}

pub(crate) fn worker_lock_name(id: Uuid) -> String {
    format!("{id}.lock")
}

fn make(folder: &Path) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(folder) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    Folder::open(folder, geteuid().as_raw()).map(drop)
}
