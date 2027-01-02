//! Do one step. Each can be repeated after a power cut, and the record moves on after it.
mod join;

use std::{thread, time::Duration};

use anima_os_disks::command::{self, running};

use super::super::{
    compare::{self, Copies},
    decision::Step,
    entries, filesystem,
    record::{self, Change, Kind, Operation, Phase, Recorded},
    refusal::Result,
    reports::{self, Balance, Replace},
    start,
};
use super::{
    boot, disk, failure,
    observe::Now,
    watch::{self, Work},
};
use crate::{Error, PERSIST};

const LOOK: Duration = Duration::from_secs(2);

pub fn perform(operation: &mut Operation, step: Step) -> Result<()> {
    match step {
        Step::Scrub => scrub(operation),
        Step::AwaitBalance => watch::kernel(Work::Balance, &members()?, || {
            Ok(matches!(filesystem::balance()?, Balance::Running(_)))
        }),
        Step::AwaitReplace => watch::kernel(Work::Replace, &members()?, || {
            Ok(matches!(filesystem::replace()?, Replace::Running(_)))
        }),
        Step::ResumeBalance => balance(&["balance", "resume", PERSIST]),
        Step::CancelReplace => {
            Work::Replace.cancel();
            Ok(())
        }
        // `next` never asks for a failure to be carried out.
        Step::Fail(problem) => Err(failure::of_problem(problem).into()),
        Step::Mark | Step::Erase | Step::Join | Step::Balance | Step::CopyBoot | Step::Finish => {
            let change = operation
                .change
                .clone()
                .ok_or(Error::Refused("The record of the drive job is damaged."))?;
            change_drive(operation, &change, step)
        }
    }
}

fn change_drive(operation: &mut Operation, change: &Change, step: Step) -> Result<()> {
    match step {
        Step::Mark => mark(operation, change),
        Step::Erase => erase(operation, change),
        Step::Join => join::join(operation, change),
        Step::Balance => mirror_everything(operation, change),
        Step::CopyBoot => {
            let now = Now::read()?;
            let target = change.target.find(&now.disks);
            boot::copy(target.ok_or(failure::TARGET_LOST)?)?;
            Ok(operation.reach(Phase::Finishing)?)
        }
        _ => finish(operation),
    }
}

fn mark(operation: &mut Operation, change: &Change) -> Result<()> {
    let _guard = watch::maintenance()?;
    let now = Now::read()?;
    let source = now.source(change)?;
    if operation.kind == Kind::Protect {
        // An update that is not finished needs the entry of the system before it.
        if entries::update_is_open()? {
            return Err(entries::UPDATE.into());
        }
        boot::remove_old_entries(source)?;
    }
    boot::mark(source, change.layout.system)?;
    Ok(operation.reach(Phase::Erasing)?)
}

fn erase(operation: &mut Operation, change: &Change) -> Result<()> {
    let _guard = watch::maintenance()?;
    if !boot::marked(Now::read()?.source(change)?, change.layout.system)? {
        return Ok(operation.reach(Phase::Marking)?);
    }
    disk::prepare(change, operation.filesystem)?;
    Ok(operation.reach(Phase::Joining)?)
}

fn mirror_everything(operation: &mut Operation, change: &Change) -> Result<()> {
    if operation.phase != Phase::Balancing {
        if operation.kind == Kind::Replace {
            forget_old_errors(change)?;
        }
        operation.reach(Phase::Balancing)?;
    }
    if operation.kind == Kind::Replace {
        use_whole_partition(change)?;
    }
    write_down_members()?;
    // `soft` leaves out what has its two copies already.
    balance(&[
        "balance",
        "start",
        "-dconvert=raid1,soft",
        "-mconvert=raid1,soft",
        PERSIST,
    ])?;
    balanced(operation)
}

/// The paths of the members that work now.
fn members() -> Result<Vec<String>> {
    let now = Now::read()?;
    Ok(now.filesystem.running().in_use)
}

fn balance(arguments: &[&str]) -> Result<()> {
    let drives = members()?;
    watch::command(running::start("btrfs", arguments)?, Work::Balance, &drives)
}

/// What the filesystem says counts, not how the command ended.
fn balanced(operation: &mut Operation) -> Result<()> {
    if filesystem::chunks()?.mirrored {
        operation.reach(Phase::Checking)?;
    }
    Ok(())
}

/// Keep the names and sizes, so that a drive that fails later can be named.
fn write_down_members() -> Result<()> {
    let now = Now::read()?;
    let members: Vec<_> = now
        .working()
        .map(|(member, disk)| Recorded {
            devid: member.devid,
            model: disk.model.clone(),
            serial: disk.serial.clone(),
            bytes: member.bytes,
        })
        .collect();
    if members.len() == 2 {
        record::save_mirror(&members)?;
    }
    Ok(())
}

/// The new member has the number of the lost one, and Btrfs keeps the error counters by number. The
/// comparison that follows finds what the new drive did wrong until now.
fn forget_old_errors(change: &Change) -> Result<()> {
    let now = Now::read()?;
    let path = now.new_member(change).ok_or(failure::TARGET_LOST)?;
    if let Err(error) = command::run("btrfs", &["device", "stats", "--reset", path]) {
        eprintln!("anima-os-storage: the error counters of the new drive stay: {error}");
    }
    Ok(())
}

/// A replace keeps the size of the old member, also on a larger partition.
fn use_whole_partition(change: &Change) -> Result<()> {
    let now = Now::read()?;
    let member = now
        .new_member(change)
        .and_then(|path| now.filesystem.at(path))
        .ok_or(failure::TARGET_LOST)?;
    let size = format!("{}:max", member.devid);
    Ok(command::run(
        "btrfs",
        &["filesystem", "resize", &size, PERSIST],
    )?)
}

fn scrub(operation: &mut Operation) -> Result<()> {
    if operation.phase != Phase::Checking {
        operation.reach(Phase::Checking)?;
    }
    let errors = compare::errors()?;
    // `-f`: after a power cut the saved statistics can still say that a scrub runs. The kernel
    // refuses a second one by itself.
    let mut running = running::start("btrfs", &["scrub", "start", "-B", "-R", "-f", PERSIST])?;
    let output = loop {
        if let Some((_, output)) = running.ended()? {
            break output;
        }
        thread::sleep(LOOK);
    };
    let Some(found) = reports::scrubbed(&String::from_utf8_lossy(&output)) else {
        // Not finished, for example because a drive went away. The next look decides.
        return Ok(());
    };
    if Now::read()?.filesystem.working().count() < 2 {
        // What it counted then are the reads from the drive that went away.
        return Ok(());
    }
    operation.corrected = operation.corrected.saturating_add(found.corrected);
    if found.uncorrectable > 0 {
        return Err(failure::DAMAGED.into());
    }
    if !compare::now_equal(errors)? {
        // Something was corrected, or a drive failed again. Compare once more.
        return Ok(operation.save()?);
    }
    if operation.kind == Kind::Check {
        Ok(operation.end(None)?)
    } else {
        Ok(operation.reach(Phase::CopyingBoot)?)
    }
}

fn finish(operation: &mut Operation) -> Result<()> {
    // Both drives must be at the same write before the mark that allows a difference goes.
    command::run("btrfs", &["filesystem", "sync", PERSIST])?;
    let now = Now::read()?;
    let drives: Vec<_> = now.working().map(|(_, disk)| disk).collect();
    if drives.len() != 2 {
        // One went away just now. The next look decides.
        return Ok(());
    }
    if compare::copies() != Copies::Equal {
        return Ok(operation.reach(Phase::Checking)?);
    }
    boot::clear(&drives)?;
    start::now_both()?;
    Ok(operation.end(None)?)
}

/// After a failure: stop work that cannot end, and take the mark back when the new drive is not a
/// working member, so that the next start does not use what is on it. Without writes the marks stay as
/// they are: the next start then goes on with the job, and the job takes them back itself.
pub fn leave(operation: &Operation) {
    let Some(change) = operation.change.as_ref().filter(|_| !crate::read_only()) else {
        return;
    };
    if let Err(error) = take_back(change) {
        let failure = failure::of(error);
        eprintln!("anima-os-storage: after the failure: {}", failure.message);
    }
}

fn take_back(change: &Change) -> Result<()> {
    let now = Now::read()?;
    if now.has_new(change) {
        return Ok(());
    }
    if matches!(
        filesystem::replace()?,
        Replace::Suspended | Replace::Running(_)
    ) {
        Work::Replace.cancel();
    }
    if filesystem::balance()? != Balance::None {
        Work::Balance.cancel();
    }
    // The mark with the new generation first: with `anima-joining` still there, the next start
    // goes on with the job, so a stop between the two is safe.
    command::run("btrfs", &["filesystem", "sync", PERSIST])?;
    let source = now.source(change)?;
    boot::part_from_here(source, now.generation(source)?)?;
    boot::forget(source)
}
