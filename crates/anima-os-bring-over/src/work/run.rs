//! The work of the unit on one job, from the step where it stopped.
pub(super) mod steps;

use std::time::{Duration, Instant};

use anima_os_jobs::{Error as JournalError, Progress, State, Unit, Worker};
use uuid::Uuid;

use super::{Outcome, Phase, Problem, Record, Setting, journal_error, name, now, run_lock};
use crate::{
    Error, Result, Wish,
    engine::{Amount, Finished, again::Trouble, staging::Staging},
    private,
};

const BEAT: Duration = Duration::from_millis(500);
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// Work on the job until it rests, ends or cannot go on.
///
/// # Errors
/// The records cannot be read or written. The unit then starts again.
pub fn run(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    // A look at the jobs holds this lock for an instant.
    let Some(_only) = setting.wait_for_lock(&run_lock(id))? else {
        return Ok(());
    };
    private::remove(&setting.launched(id))?;
    work(setting, id).inspect_err(|error| {
        if matches!(error, Error::Busy(_)) {
            // Nothing is wrong with the job, and the system starts its unit again in a moment.
            setting.expect_unit(id);
        }
    })
}

fn work(setting: &Setting<'_>, id: Uuid) -> Result<()> {
    let mut record = Record::load(setting, id)?;
    // A full drive cannot hold the next step of the journal before there is room.
    let ends = matches!(record.phase, Phase::Ending(outcome) if outcome != Outcome::Done);
    if ends || setting.cancel(id).exists() && record.can_cancel() {
        make_room(setting, &mut record)?;
    }
    let worker = match begin(setting, id) {
        Err(Error::NoSpace) if record.staging.is_some() && record.can_cancel() => {
            record.error = Some(Problem::from(Error::NoSpace));
            clear_staging(setting, &mut record);
            record.phase = Phase::Ending(Outcome::Failed);
            record.save(setting)?;
            begin(setting, id)?
        }
        other => other?,
    };
    let Some(worker) = worker else {
        return Ok(());
    };
    // Without the list, the bad files are read again.
    let trouble = private::read_sound(&setting.trouble(id)).ok().flatten();
    let run = Run {
        setting,
        record,
        trouble: trouble.unwrap_or_default(),
        finished: None,
        pulse: Pulse {
            setting,
            worker,
            last: None,
            seen: Amount::default(),
            most_files: 0,
            total: 0,
            can_pause: false,
            is_stopping: false,
        },
    };
    run.go()
}

/// `None`: the job ended.
fn begin(setting: &Setting<'_>, id: Uuid) -> Result<Option<Worker>> {
    let journal = setting.journal()?;
    let mut started = journal.start(id, now());
    if matches!(started, Err(JournalError::NotAllowed(State::Running))) {
        // The last run was killed. This looks at all jobs, and calls one interrupted that only
        // waits for its unit.
        journal.recover(now()).map_err(journal_error)?;
        started = journal.start(id, now());
    }
    match started {
        Err(JournalError::NotAllowed(_)) => Ok(None),
        other => other.map(Some).map_err(journal_error),
    }
}

struct Run<'a> {
    setting: &'a Setting<'a>,
    record: Record,
    trouble: Trouble,
    /// Open from the first use to the end of the run, because it knows what this run read itself.
    finished: Option<Finished>,
    pulse: Pulse<'a>,
}

impl Run<'_> {
    fn go(mut self) -> Result<()> {
        let outcome = match self.steps() {
            Ok(Some(outcome)) => outcome,
            Ok(None) => {
                private::remove(&self.setting.pause(self.record.id))?;
                return self.rest("ready");
            }
            Err(Error::Stopped(Wish::Pause)) => {
                self.record.wanted = false;
                self.save()?;
                private::remove(&self.setting.pause(self.record.id))?;
                return self.rest("paused");
            }
            Err(Error::Stopped(Wish::Cancel)) => Outcome::Cancelled,
            Err(error) => {
                self.record.error = Some(Problem::from(error));
                if error == Error::FolderFull {
                    self.note_room();
                }
                if !self.is_the_end(error) {
                    eprintln!(
                        "anima-os-bring-over: {} is interrupted: {}",
                        self.record.id,
                        error.code()
                    );
                    // Without an end from its worker, the journal calls the job interrupted.
                    return self.save();
                }
                Outcome::Failed
            }
        };
        self.end(outcome)
    }

    /// Whether trying again later is of no use. What has cost a long copy is not thrown away for
    /// trouble that a person can end.
    fn is_the_end(&self, error: Error) -> bool {
        match self.record.phase {
            Phase::Placing => error == Error::FolderGone,
            Phase::Checking if self.record.changed.is_none() => {
                error.ends_a_copy() || error.tries() == 0
            }
            _ => error.ends_a_copy(),
        }
    }

    /// The person sees the new numbers, and `resume` compares with them.
    fn note_room(&mut self) {
        if let Some(check) = &mut self.record.check {
            let now = self.setting.host.shelf(self.record.folder);
            check.free_bytes = now.ok().and_then(|now| now.free);
            check.fits = Some(false);
        }
    }

    fn rest(self, step: &str) -> Result<()> {
        let rested = self.pulse.worker.wait(name(step)?, now());
        rested
            .map(drop)
            .map_err(|unfinished| journal_error(unfinished.error))
    }

    /// Clean up, and only then tell the journal. Each part can be done twice.
    fn end(mut self, outcome: Outcome) -> Result<()> {
        let id = self.record.id;
        self.record.phase = Phase::Ending(outcome);
        if outcome == Outcome::Done {
            self.record.save(self.setting)?;
        } else {
            let placed = self.record.placed_amount;
            self.record.done = (!self.record.placed.is_empty()).then_some(placed);
            // The room first: this copy can have filled the drive that holds the records.
            if outcome == Outcome::Cancelled {
                make_room(self.setting, &mut self.record)?;
            } else {
                clear_staging(self.setting, &mut self.record);
            }
            self.record.save(self.setting)?;
        }
        private::remove(&self.setting.secret(id))?;
        clear(self.setting, &mut self.record)?;
        self.record.wanted = false;
        self.record.ended_at.get_or_insert_with(now);
        self.record.save(self.setting)?;
        let mut worker = self.pulse.worker;
        if outcome == Outcome::Cancelled && !worker.cancel_requested().unwrap_or(false) {
            // The journal could not hold the wish before.
            worker
                .step(name("cancel")?, true, now())
                .map_err(journal_error)?;
            let journal = self.setting.journal()?;
            journal.request_cancel(id, now()).map_err(journal_error)?;
        }
        let ended = match outcome {
            Outcome::Done => worker.succeed(now()),
            Outcome::Cancelled => worker.cancelled(now()),
            Outcome::Failed => {
                let code = self
                    .record
                    .error
                    .map_or("failed".into(), |error| error.code);
                worker.fail(name(&code)?, now())
            }
        };
        ended
            .map(drop)
            .map_err(|unfinished| journal_error(unfinished.error))?;
        private::remove(&self.setting.cancel(id))
    }

    fn save(&self) -> Result<()> {
        let trouble = self.trouble.remembered();
        if trouble != Trouble::default() {
            private::write(&self.setting.trouble(self.record.id), &trouble)?;
        }
        self.record.save(self.setting)
    }

    /// Try a step again while its trouble can pass by itself. Each file that got safe in between
    /// gives it all its tries back.
    fn patiently<T>(&mut self, step: fn(&mut Self) -> Result<T>) -> Result<T> {
        let (mut tries, mut best) = (0, 0);
        loop {
            let error = match step(self) {
                Ok(done) => return Ok(done),
                Err(error) => error,
            };
            if self.pulse.most_files > best {
                (tries, best) = (0, self.pulse.most_files);
            }
            if tries >= error.tries() {
                return Err(error);
            }
            let wait = self.setting.wait.saturating_mul(1 << tries.min(6));
            tries += 1;
            let end = Instant::now() + wait.min(LONGEST_WAIT);
            while Instant::now() < end {
                self.pulse.require_no_wish()?;
                std::thread::sleep(BEAT.min(wait));
            }
        }
    }
}

/// What a cancelled job does not need any more. This writes nothing.
fn make_room(setting: &Setting<'_>, record: &mut Record) -> Result<()> {
    private::remove(&setting.secret(record.id))?;
    clear_staging(setting, record);
    Ok(())
}

/// A private folder that does not go now stays in the record, for the next start of the server.
fn clear_staging(setting: &Setting<'_>, record: &mut Record) {
    if record.staging.is_some() {
        match remove_staging(setting, record) {
            Ok(()) => record.staging = None,
            Err(error) => eprintln!(
                "anima-os-bring-over: a part of {} stays: {}",
                record.id,
                error.code()
            ),
        }
    }
}

/// Remove what a job that ended has left.
pub(super) fn clear(setting: &Setting<'_>, record: &mut Record) -> Result<()> {
    clear_staging(setting, record);
    for left in setting.leftovers(record.id) {
        private::remove(&left)?;
    }
    Ok(())
}

fn remove_staging(setting: &Setting<'_>, record: &Record) -> Result<()> {
    let shelf = match setting.host.shelf(record.folder) {
        // It went away with the whole folder.
        Err(Error::FolderGone) => return Ok(()),
        other => other?,
    };
    let shared = steps::shared(&shelf.path)?;
    match Staging::find(shared, record.id, record.staging)? {
        Some(staging) => staging.remove(),
        None => Ok(()),
    }
}

/// The link between the work and the person: the progress one way, the wishes the other way.
struct Pulse<'a> {
    setting: &'a Setting<'a>,
    worker: Worker,
    last: Option<Instant>,
    seen: Amount,
    most_files: u64,
    total: u64,
    /// Only a copy rests on a wish. A job that rests in another step would not go on.
    can_pause: bool,
    /// The wish to cancel was heard. What ends the job then is tried again like any other step.
    is_stopping: bool,
}

impl Pulse<'_> {
    fn beat(&mut self, done: Amount) -> Result<()> {
        self.seen = done;
        self.most_files = self.most_files.max(done.files);
        if self.last.is_some_and(|last| last.elapsed() < BEAT) {
            return Ok(());
        }
        self.last = Some(Instant::now());
        // The work does not stop because its progress cannot be shown.
        let _ = private::write(&self.setting.progress(self.worker.record().id), &done);
        let progress = Progress {
            done: done.bytes,
            total: (self.total > 0).then(|| self.total.max(done.bytes)),
            unit: Unit::Bytes,
        };
        let _ = self.worker.progress(progress, Instant::now());
        self.require_no_wish()
    }

    fn require_no_wish(&self) -> Result<()> {
        if self.is_stopping {
            return Ok(());
        }
        // A record that cannot be read now is read again at the next beat.
        let id = self.worker.record().id;
        if self.worker.cancel_requested().unwrap_or(false) || self.setting.cancel(id).exists() {
            return Err(Error::Stopped(Wish::Cancel));
        }
        if self.can_pause && self.setting.pause(id).exists() {
            return Err(Error::Stopped(Wish::Pause));
        }
        Ok(())
    }
}
