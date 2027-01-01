//! Erase the confirmed drive and make it a member. The only code of the job that writes to it
//! before it is a member.
use std::{thread, time::Duration};

use anima_os_disks::{
    command::{self, running},
    disks,
    hold::Hold,
    wipe,
};
use uuid::Uuid;

use super::super::{
    decision::Problem,
    filesystem,
    plan::space::SYSTEM_START_MIB,
    record::Change,
    refusal::{Error, Result},
    target::{self, State},
};
use super::{failure, observe::Now};
use crate::PERSIST;

const BOOT_START_MIB: u64 = 1;
/// Adding a drive first tells it that all its blocks are free, which a large one can take long for.
const ADD_LIMIT: Duration = Duration::from_secs(3600);

fn changed() -> Error {
    failure::of_problem(Problem::TargetChanged).into()
}

/// Erase the drive, give it the two partitions of the plan and format the boot partition. The
/// start rule stops at a member whose boot partition it cannot read, so this comes before it
/// joins. There is no loader yet, so the computer cannot start from this drive.
pub fn prepare(change: &Change) -> Result<()> {
    let now = Now::read()?;
    let disk = change.target.find(&now.disks).ok_or_else(changed)?;
    let in_use = now
        .filesystem
        .members
        .iter()
        .filter(|member| member.working || member.devid == 0)
        .filter_map(|member| member.path.as_deref())
        .any(|path| filesystem::holds(disk, path));
    if in_use {
        return Err(changed());
    }
    let hold = wipe::erase_confirmed(
        disk,
        |live| {
            matches!(
                change.target.state(&change.layout, live),
                State::Before | State::Ours
            )
        },
        &[BOOT_START_MIB, SYSTEM_START_MIB],
    )?;
    hold.verify()?;
    // The drive has nothing to wipe any more, and `sfdisk` must not decide about that itself.
    let quiet = ["--quiet", "--wipe", "never", "--wipe-partitions", "never"];
    let arguments = [quiet.as_slice(), &[&disk.path]].concat();
    running::run_with_input("sfdisk", &arguments, &change.layout.script())?;
    command::run("udevadm", &["settle"])?;
    disks::partitions(disk, 2)?;
    let boot = part(change, &hold, change.layout.boot)?;
    command::run("mkfs.vfat", &["-n", &change.boot_label, &boot])?;
    command::run("udevadm", &["settle"])?;
    command::run("sync", &[])?;
    Ok(hold.verify()?)
}

/// The path of a new partition, when the held drive is still the confirmed one and has it.
fn part(change: &Change, hold: &Hold, id: Uuid) -> Result<String> {
    for _ in 0..20 {
        let disks = disks::scan()?;
        let disk = change.target.find(&disks).ok_or_else(changed)?;
        hold.verify()?;
        if hold.is(disk) && change.target.state(&change.layout, disk) == State::Ours {
            let part = target::partition(disk, id).ok_or_else(changed)?;
            return Ok(part.path.clone());
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err(changed())
}

/// Hold the drive again, possibly after a restart, and clear what an earlier try left in the new
/// system partition.
pub fn ready(change: &Change) -> Result<(Hold, String)> {
    let now = Now::read()?;
    let disk = change.target.find(&now.disks).ok_or_else(changed)?;
    let hold = Hold::open(disk, false)?;
    let system = part(change, &hold, change.layout.system)?;
    // This refuses a partition that is in use, so a member cannot lose its contents here.
    command::run("wipefs", &["--all", &system])?;
    hold.verify()?;
    Ok((hold, system))
}

pub fn add(hold: &Hold, system: &str) -> Result<()> {
    hold.verify()?;
    Ok(command::run_within(
        "btrfs",
        &["device", "add", system, PERSIST],
        ADD_LIMIT,
    )?)
}
