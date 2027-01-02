//! Carry out the recorded drive job, from wherever it stopped.
mod boot;
mod disk;
pub mod failure;
mod observe;
pub mod status;
mod steps;
mod watch;

use std::{
    fs::{File, OpenOptions, TryLockError},
    os::unix::fs::OpenOptionsExt as _,
    thread,
    time::{Duration, Instant},
};

use anima_os_disks::command;

use super::{
    compare::{self, Copies},
    decision::{Problem, Step, next},
    record::{self, Failure, Operation, Phase},
    refusal::{Error, Refusal, Result},
    start::{self, Start},
};

const LOCK: &str = "/run/anima-os/drives.lock";
const UNIT: &str = "anima-drive-operation.service";
const READING: &str = "anima-drive-health.service";
/// The program that started the job lets go of the lock soon.
const LOCK_LIMIT: Duration = Duration::from_secs(60);
/// A drive can come late after a start, so a job does not give up on it at once.
const PATIENCE: Duration = Duration::from_secs(90);
const PAUSE: Duration = Duration::from_secs(3);
/// The same step this often without getting further means that it does not work.
const TRIES: usize = 3;

const NOTHING_TO_RESUME: Refusal = Refusal::new(
    "nothing-to-resume",
    "No drive job stopped with an error that it can go on from. Make a new plan.",
);

/// The lock of all drive work, or `None` while another program has it.
pub fn lock() -> crate::Result<Option<File>> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(LOCK)?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

/// The caller has the lock, so no job is at work. `start` could meet the unit while an earlier job
/// is just ending, and would then do nothing.
pub fn begin() -> crate::Result<()> {
    Ok(command::run("systemctl", &["restart", "--no-block", UNIT])?)
}

/// Go on with a job that failed after the new drive had joined, or compare the copies again when a
/// drive had errors. It erases nothing, so it needs no new plan.
pub fn resume() -> Result<()> {
    crate::require_root("Changing the drives needs local root authority.")?;
    let _only = lock()?.ok_or(Error::Busy("A drive job is already at work."))?;
    let mut operation = record::operation()?;
    let failed = operation
        .as_mut()
        .filter(|operation| operation.failed() && operation.phase > Phase::Joining);
    if let Some(operation) = failed {
        operation.resume()?;
    } else {
        // The unit asks for the comparison by itself.
        let whole = start::read() == Start::Both;
        if !whole || compare::copies() == Copies::Equal {
            return Err(NOTHING_TO_RESUME.into());
        }
    }
    begin()?;
    Ok(status::print(operation.as_ref())?)
}

/// The work of the unit, which also runs at every start.
pub fn run() -> Result<()> {
    crate::require_root("Changing the drives needs local root authority.")?;
    let _only = patient_lock()?;
    compare::ask_for_check()?;
    let Some(mut operation) = record::operation()?.filter(Operation::active) else {
        return Ok(());
    };
    if let Err(error) = carry_out(&mut operation) {
        end_with(&mut operation, failure::of(error))?;
    }
    // The page shows the last reading, which is from before the job.
    Ok(command::run(
        "systemctl",
        &["start", "--no-block", READING],
    )?)
}

/// Also the work after a failure, and the write of the record, can be what makes the kernel stop all
/// writes. So the answer is looked at again after each.
fn end_with(operation: &mut Operation, failure: Failure) -> crate::Result<()> {
    steps::leave(operation);
    let failure = still_true(operation, failure);
    eprintln!("anima-os-storage: {}: {}", failure.code, failure.message);
    if let Err(error) = operation.end(Some(failure.clone())) {
        eprintln!("anima-os-storage: the end of the job is kept for this start only: {error}");
        // The record stays open, so the next start goes on, and this start has an answer for a person.
        operation.error = Some(still_true(operation, failure));
        record::keep_for_this_start(operation)?;
    }
    Ok(())
}

/// Most failures say that the server works. It does not when it cannot write.
fn still_true(operation: &Operation, failure: Failure) -> Failure {
    if crate::read_only() {
        failure::of_read_only(observe::gone(operation.change.as_ref())).record()
    } else {
        failure
    }
}

fn patient_lock() -> Result<File> {
    let deadline = Instant::now() + LOCK_LIMIT;
    loop {
        if let Some(lock) = lock()? {
            return Ok(lock);
        }
        if Instant::now() >= deadline {
            return Err(Error::Busy("Another program works on the drives."));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn carry_out(operation: &mut Operation) -> Result<()> {
    let mut done = Vec::new();
    let patience = Instant::now() + PATIENCE;
    while operation.phase != Phase::Done {
        if crate::read_only() {
            // No step can work until a restart, also when the drive comes back.
            return Err(failure::of_read_only(observe::gone(operation.change.as_ref())).into());
        }
        let seen = observe::seen(operation)?;
        let step = next(operation.kind, operation.phase, &seen);
        if let Step::Fail(problem) = step {
            // Time can bring a drive back, and not a word of the loader.
            if problem == Problem::NoLoaderWord || Instant::now() >= patience {
                return Err(failure::of_problem(problem).into());
            }
            thread::sleep(PAUSE);
            continue;
        }
        if done.iter().filter(|earlier| **earlier == step).count() >= TRIES {
            return Err(failure::repeated(step).into());
        }
        done.push(step);
        steps::perform(operation, step)?;
    }
    Ok(())
}
