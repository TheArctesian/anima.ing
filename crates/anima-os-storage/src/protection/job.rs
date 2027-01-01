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
    compare,
    decision::{Step, next},
    record::{self, Operation, Phase},
    refusal::{Error, Refusal, Result},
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
pub fn start() -> crate::Result<()> {
    Ok(command::run("systemctl", &["restart", "--no-block", UNIT])?)
}

/// Go on with a job that failed after the new drive had joined. It erases nothing, so it needs no
/// new plan.
pub fn resume() -> Result<()> {
    crate::require_root("Changing the drives needs local root authority.")?;
    let _only = lock()?.ok_or(Error::Busy("A drive job is already at work."))?;
    let mut operation = record::operation()?
        .filter(|operation| operation.failed() && operation.phase > Phase::Joining)
        .ok_or(NOTHING_TO_RESUME)?;
    operation.resume()?;
    start()?;
    status::print(Some(&operation))?;
    Ok(())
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
        let failure = failure::of(error);
        eprintln!("anima-os-storage: {}: {}", failure.code, failure.message);
        steps::leave(&operation);
        operation.end(Some(failure))?;
    }
    // The page shows the last reading, which is from before the job.
    Ok(command::run(
        "systemctl",
        &["start", "--no-block", READING],
    )?)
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
        let seen = observe::seen(operation)?;
        let step = next(operation.kind, operation.phase, &seen);
        if let Step::Fail(problem) = step {
            if Instant::now() >= patience {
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
