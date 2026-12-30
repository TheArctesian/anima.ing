//! The jobs of this server: what each one copies, and how far it is.
//!
//! The journal of `anima-os-jobs` says whether a job runs and how it ended. The record here says
//! what the job is about and which step comes next.
pub mod browse;
pub mod desk;
pub mod dismiss;
mod record;
pub mod recover;
pub mod run;
mod status;
mod supply;

use std::{
    fs::File,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

use anima_os_jobs::{Folders, Journal, Name};
use uuid::Uuid;

pub use record::Origin;
pub(crate) use record::{Changed, Check, Outcome, Phase, Problem, Record};
pub use status::status;

use crate::{
    Error, Result,
    engine::{Access, again::Reading},
    host::Host,
    private,
};

const OWNER: &str = "bring-over";
/// A job with this error can only be cancelled.
const NOTHING_LEFT: Error = Error::NotFound("The source has nothing of the choice any more.");
const LOCK_LIMIT: Duration = Duration::from_secs(5);
/// A unit that did not begin its work in this time does not come any more.
const START_LIMIT: Duration = Duration::from_secs(60);

/// The server around the jobs, and the places of their records.
pub struct Setting<'a> {
    pub host: &'a dyn Host,
    /// Survives a restart, for example `/persist/anima-bring-over`.
    pub state: PathBuf,
    /// Empty after a restart, for example `/run/anima-bring-over`.
    pub volatile: PathBuf,
    pub jobs: Folders,
    pub access: Access,
    pub reading: Reading,
    /// The first wait after a source went away. Later waits are longer.
    pub wait: Duration,
}

impl<'a> Setting<'a> {
    #[must_use]
    pub fn of_this_server(host: &'a dyn Host) -> Self {
        Self {
            host,
            state: "/persist/anima-bring-over".into(),
            volatile: "/run/anima-bring-over".into(),
            jobs: Folders {
                records: "/persist/anima-jobs".into(),
                volatile: "/run/anima-jobs".into(),
            },
            access: Access::SHARED,
            reading: Reading::SYSTEM,
            wait: Duration::from_secs(5),
        }
    }

    fn journal(&self) -> Result<Journal> {
        Journal::open(&self.jobs, name(OWNER)?).map_err(journal_error)
    }

    fn file(&self, job: Uuid, kind: &str) -> PathBuf {
        self.state.join(format!("{job}.{kind}"))
    }

    /// The record of the job.
    fn record(&self, job: Uuid) -> PathBuf {
        self.file(job, "json")
    }

    /// The password, while the job is open.
    fn secret(&self, job: Uuid) -> PathBuf {
        self.file(job, "secret")
    }

    /// The list of the files that are safe already.
    fn finished(&self, job: Uuid) -> PathBuf {
        self.file(job, "finished")
    }

    /// The wish of a person to pause.
    fn pause(&self, job: Uuid) -> PathBuf {
        self.file(job, "pause")
    }

    /// What gets a name in the shared folder in the last step.
    fn placing(&self, job: Uuid) -> PathBuf {
        self.file(job, "placing")
    }

    /// The files at the source that cannot be read.
    fn trouble(&self, job: Uuid) -> PathBuf {
        self.file(job, "trouble")
    }

    /// The wish of a person to cancel, when the journal cannot hold it. It is in the memory, because
    /// the drive can be full.
    fn cancel(&self, job: Uuid) -> PathBuf {
        self.volatile.join(format!("{job}.cancel"))
    }

    /// The same wish for the next start of the server, when the drive has room for it.
    fn kept_cancel(&self, job: Uuid) -> PathBuf {
        self.file(job, "cancel")
    }

    /// The small files of a job that mean nothing after its end.
    fn leftovers(&self, job: Uuid) -> [PathBuf; 7] {
        [
            self.finished(job),
            self.pause(job),
            self.placing(job),
            self.trouble(job),
            self.kept_cancel(job),
            self.progress(job),
            self.launched(job),
        ]
    }

    /// The unit was asked to start and did not come yet. It is in the memory, because no unit
    /// comes any more after a power loss.
    fn launched(&self, job: Uuid) -> PathBuf {
        self.volatile.join(format!("{job}.launched"))
    }

    fn expect_unit(&self, job: Uuid) {
        // Without the mark, the job only looks interrupted for a moment.
        let _ = File::create(self.launched(job));
    }

    /// Save `change`, which gives the job work, and start its unit. The mark comes first, so that
    /// nobody sees the work without a unit.
    fn launch(&self, job: Uuid, change: impl FnOnce() -> Result<()>) -> Result<()> {
        self.expect_unit(job);
        let started = change().and_then(|()| self.host.launch(job));
        started.inspect_err(|_| {
            let _ = private::remove(&self.launched(job));
        })
    }

    /// Whether the unit comes in a moment.
    fn is_starting(&self, job: Uuid) -> bool {
        let asked = std::fs::metadata(self.launched(job)).and_then(|mark| mark.modified());
        asked.is_ok_and(|asked| asked.elapsed().is_ok_and(|time| time < START_LIMIT))
    }

    /// Whether the job has a unit. The unit takes its lock before it removes the mark. A trouble
    /// here must not call a job interrupted that runs.
    fn has_unit(&self, job: Uuid) -> bool {
        self.is_starting(job)
            || match File::open(self.volatile.join(run_lock(job))) {
                Ok(lock) => lock.try_lock_shared().is_err(),
                Err(error) => error.kind() != std::io::ErrorKind::NotFound,
            }
    }

    fn progress(&self, job: Uuid) -> PathBuf {
        self.volatile.join(format!("{job}.progress"))
    }

    /// Only one command changes the list of jobs at a time.
    fn lock(&self) -> Result<File> {
        let held = self.wait_for_lock("lock")?;
        held.ok_or(Error::Busy("Another change runs now. Try again soon."))
    }

    fn wait_for_lock(&self, name: &str) -> Result<Option<File>> {
        let start = Instant::now();
        loop {
            let held = self.try_lock(name)?;
            if held.is_some() || start.elapsed() > LOCK_LIMIT {
                return Ok(held);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn try_lock(&self, name: &str) -> Result<Option<File>> {
        let mut options = File::options();
        options.create(true).truncate(false).write(true);
        let file = options.open(self.volatile.join(name));
        let file = file.map_err(Error::at_records)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(error)) => Err(Error::at_records(error)),
        }
    }
}

/// Held for as long as the unit of the job works.
fn run_lock(job: Uuid) -> String {
    format!("{job}.run")
}

fn name(word: &str) -> Result<Name> {
    word.replace('_', "-").try_into().map_err(journal_error)
}

/// Seconds since 1970.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn journal_error(error: anima_os_jobs::Error) -> Error {
    use anima_os_jobs::Error as Journal;
    match error {
        Journal::NotFound => Error::NotFound("There is no such copy."),
        Journal::Conflict => Error::BadRequest("This request belongs to another copy."),
        Journal::Full => Error::TooMany("Too many copies are open. Finish or cancel one."),
        Journal::Busy => Error::Busy("The copy is busy. Try again soon."),
        Journal::NotAllowed(_) => Error::NotReady,
        Journal::Io(error) => Error::at_records(error),
        Journal::Name | Journal::Subject | Journal::Damaged => {
            Error::Failed("The record of the copy cannot be read.")
        }
    }
}
