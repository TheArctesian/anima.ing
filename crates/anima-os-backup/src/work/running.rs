//! Work that takes long: its record in the job list, a way to stop it, and what a crash left.
use std::{
    collections::BTreeSet,
    fs::{self, File},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

use anima_os_jobs::{
    AfterRestart, Draft, Error, Journal, Name, Progress, StartedBy, Subject, Unit, Worker,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Backup, Point, Space, places::absent};
use crate::{
    answer::CancelAsked,
    durable,
    failure::{Failure, Reason},
    restic::Progress as Step,
};

const GIB: u64 = 1024 * 1024 * 1024;
/// Work does not start below this, and stops below half of it.
const FREE_TO_START: u64 = 10 * GIB;
const FREE_TO_GO_ON: u64 = 5 * GIB;

/// The answer of long work, or the job that already has this identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Answered<T> {
    Done(T),
    Same(SameJob),
}

/// The work was not started again. The job list says how it goes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SameJob {
    pub job: Uuid,
    pub already_started: bool,
}

pub(super) enum Begun {
    New(Box<Running>),
    Same(SameJob),
}

/// The lock and the job of work that a person asked for.
pub(super) enum Entered {
    New(File, Box<Running>),
    Same(SameJob),
}

/// What must go away when the work ends, also after a power loss.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Unfinished {
    pub points: Vec<Point>,
    /// Shared folders that a restore made and did not finish.
    pub folders: BTreeSet<Uuid>,
}

pub(super) struct Running {
    worker: Worker,
    /// How many things are done, and how many there are, when the job is about all of them.
    things: Option<(u64, u64)>,
}

impl Running {
    pub fn id(&self) -> Uuid {
        self.worker.record().id
    }

    pub fn step(&mut self, name: &str, now: i64) -> Result<(), Failure> {
        if self.things.is_some() {
            // One step for all things, because a new step hides how many are done.
            return Ok(());
        }
        let step = word(name)?;
        self.worker
            .step(step, true, now.unsigned_abs())
            .map_err(|error| failed(&error))
    }

    pub fn show(&mut self, step: Step) {
        let progress = match self.things {
            None => Progress {
                done: step.done,
                total: step.total.filter(|total| *total >= step.done),
                unit: Unit::Bytes,
            },
            Some((done, total)) => Progress {
                done,
                total: Some(total),
                unit: Unit::Things,
            },
        };
        // The work goes on when nobody can see how far it is.
        let _ = self.worker.progress(progress, Instant::now());
    }

    /// From here the progress counts things.
    pub fn count_things(&mut self, total: usize, now: i64) -> Result<(), Failure> {
        self.step("copying", now)?;
        self.things = Some((0, u64::try_from(total).unwrap_or(u64::MAX)));
        self.show(Step::default());
        Ok(())
    }

    pub fn thing_done(&mut self) {
        if let Some((done, _)) = &mut self.things {
            *done += 1;
        }
        self.show(Step::default());
    }

    pub fn cancelled(&self) -> bool {
        self.worker.cancel_requested().unwrap_or(false)
    }

    pub fn end(self, reason: Option<Reason>, now: i64) -> Result<(), Failure> {
        let at = now.unsigned_abs();
        let asked = self.cancelled();
        let ended = match reason {
            None => self.worker.succeed(at),
            Some(Reason::Cancelled) if asked => self.worker.cancelled(at),
            Some(reason) => self.worker.fail(word(reason.word())?, at),
        };
        ended
            .map(drop)
            .map_err(|unfinished| failed(&unfinished.error))
    }
}

impl Backup<'_> {
    /// Asks a running job to stop.
    ///
    /// # Errors
    /// The job is unknown or cannot stop now.
    pub fn cancel(&self, job: Uuid) -> Result<CancelAsked, Failure> {
        let journal = self.journal()?;
        let asked = journal.request_cancel(job, self.now().unsigned_abs());
        asked.map_err(|error| failed(&error))?;
        Ok(CancelAsked {
            job,
            cancel_requested: true,
        })
    }

    /// Cleans up after a crash or a power loss.
    ///
    /// # Errors
    /// Other work is running, or something could not be removed.
    pub fn recover(&self) -> Result<(), Failure> {
        let _lock = self.lock()?;
        self.recover_now()
    }

    /// The caller holds the lock, so no work of this program is running.
    pub(super) fn recover_now(&self) -> Result<(), Failure> {
        let journal = self.journal()?;
        let recovered = journal.recover(self.now().unsigned_abs());
        recovered.map_err(|error| failed(&error))?;
        let left: Unfinished = durable::read(&self.paths.unfinished())?;
        self.recover_points()?;
        for folder in &left.folders {
            self.shared.erase(*folder)?;
        }
        if !left.folders.is_empty() {
            self.left_behind(|left| left.folders.clear())?;
        }
        self.recover_keys()?;
        let restores = fs::read_dir(self.paths.restores()).into_iter().flatten();
        for entry in restores.filter_map(Result::ok) {
            if entry.file_name().to_string_lossy().ends_with(UNFINISHED) {
                fs::remove_dir_all(entry.path()).map_err(|_| {
                    Failure::internal("An unfinished restore could not be removed.")
                })?;
            }
        }
        Ok(())
    }

    /// Removes what a program that was killed left of a typed key. The keys of adopted places stay.
    fn recover_keys(&self) -> Result<(), Failure> {
        let keys = fs::read_dir(self.paths.typed_keys()).into_iter().flatten();
        for key in keys.filter_map(Result::ok) {
            if !key.file_name().to_string_lossy().ends_with(".password") {
                absent(&key.path())?;
            }
        }
        Ok(())
    }

    /// Removes the restore points that only served a copy.
    pub(super) fn recover_points(&self) -> Result<(), Failure> {
        let left: Unfinished = durable::read(&self.paths.unfinished())?;
        for point in &left.points {
            self.shared.remove_point(point)?;
        }
        if left.points.is_empty() {
            return Ok(());
        }
        self.left_behind(|left| left.points.clear())
    }

    /// Takes the lock, cleans up after a crash and starts a job.
    pub(super) fn enter(
        &self,
        work: (&str, &str),
        job: Option<Uuid>,
        by: StartedBy,
    ) -> Result<Entered, Failure> {
        let lock = match self.lock() {
            // The program that holds the lock can be the one that does this same job.
            Err(failure) if failure.reason == Reason::Busy => {
                let known = job.filter(|job| self.journal().is_ok_and(|all| all.get(*job).is_ok()));
                return known.map(same).map(Entered::Same).ok_or(failure);
            }
            lock => lock?,
        };
        self.recover_now()?;
        Ok(match self.begin(work, job, by)? {
            Begun::New(running) => Entered::New(lock, running),
            Begun::Same(same) => Entered::Same(same),
        })
    }

    pub(super) fn left_behind(&self, change: impl FnOnce(&mut Unfinished)) -> Result<(), Failure> {
        let mut left: Unfinished = durable::read(&self.paths.unfinished())?;
        change(&mut left);
        durable::write(&self.paths.unfinished(), &left)
    }

    pub(super) fn journal(&self) -> Result<Journal, Failure> {
        Journal::open(&self.paths.jobs, word("backup")?).map_err(|error| failed(&error))
    }

    /// Puts work in the job list and starts it, once for each identifier.
    pub(super) fn begin(
        &self,
        (kind, subject): (&str, &str),
        id: Option<Uuid>,
        by: StartedBy,
    ) -> Result<Begun, Failure> {
        let journal = self.journal()?;
        let now = self.now().unsigned_abs();
        let draft = Draft {
            id: id.unwrap_or_else(Uuid::now_v7),
            kind: word(kind)?,
            subject: subject_of(subject)?,
            after_restart: AfterRestart::None,
        };
        let record = journal
            .retry(draft, by, now)
            .map_err(|error| failed(&error))?;
        let same = Begun::Same(same(record.id));
        match journal.start(record.id, now) {
            Ok(worker) => Ok(Begun::New(Box::new(Running {
                worker,
                things: None,
            }))),
            Err(Error::Busy | Error::NotAllowed(_)) => Ok(same),
            Err(error) => Err(failed(&error)),
        }
    }

    /// Runs `work` and stops it when a person cancels the job or the server gets full.
    pub(super) fn watched<T>(
        &self,
        running: &mut Running,
        work: impl FnOnce(&mut Running, &AtomicBool) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        self.room_to_start()?;
        let (journal, id) = (self.journal()?, running.id());
        let (host, state) = (self.host, &self.paths.state);
        let (stop, full) = (AtomicBool::new(false), AtomicBool::new(false));
        let result = thread::scope(|scope| {
            let (ended, wait) = mpsc::channel::<()>();
            scope.spawn(|| {
                let wait = wait;
                while wait.recv_timeout(Duration::from_secs(1)) == Err(RecvTimeoutError::Timeout) {
                    let cancelled = journal.get(id).is_ok_and(|job| job.cancel_requested);
                    let low = host
                        .space(state)
                        .is_ok_and(|space| space.free < FREE_TO_GO_ON);
                    full.fetch_or(low, Ordering::Relaxed);
                    stop.fetch_or(cancelled || low, Ordering::Relaxed);
                }
            });
            let result = work(running, &stop);
            drop(ended);
            result
        });
        let full = full.load(Ordering::Relaxed);
        result.map_err(|failure| match failure.reason {
            Reason::Cancelled if full => SERVER_FULL,
            _ => failure,
        })
    }

    /// Work holds a snapshot, which keeps the space of deleted files.
    pub(super) fn room_to_start(&self) -> Result<Space, Failure> {
        let space = self.host.space(&self.paths.state)?;
        if space.free < FREE_TO_START || space.free < space.total / 10 {
            return Err(SERVER_FULL);
        }
        Ok(space)
    }

    /// The size of the largest restore that fits. It needs a tenth more than its size, and leaves
    /// enough for other work.
    pub(super) fn room(&self) -> Result<u64, Failure> {
        Ok((self.room_to_start()?.free - FREE_TO_START) / 11 * 10)
    }

    pub(super) fn room_for(&self, bytes: u64) -> Result<(), Failure> {
        if bytes > self.room()? {
            return Err(SERVER_FULL);
        }
        Ok(())
    }
}

/// The end of the name of a folder that a restart removes.
pub(super) const UNFINISHED: &str = ".unfinished";

const SERVER_FULL: Failure = Failure::new(
    Reason::NoSpace,
    "The server has too little free space for this work.",
);

const fn same(job: Uuid) -> SameJob {
    SameJob {
        job,
        already_started: true,
    }
}

fn word(text: &str) -> Result<Name, Failure> {
    let name = Name::try_from(text.replace('_', "-"));
    name.map_err(|_| Failure::internal("A name in the job list is not valid."))
}

/// A folder name is a valid subject, but a name from an old copy can be anything.
fn subject_of(text: &str) -> Result<Subject, Failure> {
    Subject::try_from(text)
        .or_else(|_| Subject::try_from("Shared folder"))
        .map_err(|_| Failure::internal("A name in the job list is not valid."))
}

fn failed(error: &Error) -> Failure {
    match error {
        Error::Busy => Reason::Busy.into(),
        Error::NotFound => Failure::refused("This job does not exist."),
        Error::Conflict => Failure::refused("This job identifier belongs to other work."),
        Error::NotAllowed(_) => Failure::refused("This job cannot do that now."),
        Error::Full => Failure::new(Reason::NeedsPerson, "Too many jobs wait for a person."),
        _ => Failure::internal("The job list could not be read or written."),
    }
}
