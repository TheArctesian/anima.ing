//! Erase the confirmed drive and make it a member. The only code of the job that writes to it
//! before it is a member.
use std::{thread, time::Duration};

use anima_os_disks::{
    command::{self, running},
    disks::{self, Disk},
    hold::Hold,
    release::erasable::Running,
    wipe,
};
use uuid::Uuid;

use super::super::{
    decision::Problem,
    filesystem::{self, Filesystem},
    new_drive::{self, State},
    plan::space::SYSTEM_START_MIB,
    record::Change,
    refusal::{Error, Result},
};
use super::{failure, observe::Now};
use crate::PERSIST;

const BOOT_START_MIB: u64 = 1;
/// Adding a drive first tells it that all its blocks are free, which a large one can take long for.
const ADD_LIMIT: Duration = Duration::from_secs(3600);
const UNREADABLE: anima_os_disks::Error = anima_os_disks::Error::Refused(
    "The members of the system filesystem cannot be read; nothing was written to the drive.",
);
const TABLE_TRIES: u32 = 10;
const TABLE_PAUSE: Duration = Duration::from_secs(2);

fn changed() -> Error {
    failure::of_problem(Problem::TargetChanged).into()
}

/// Erase the drive, give it the two partitions of the plan and format the boot partition. The
/// start rule stops at a member whose boot partition it cannot read, so this comes before it
/// joins. There is no loader yet, so the computer cannot start from this drive.
pub fn prepare(change: &Change, filesystem: Uuid) -> Result<()> {
    let now = Now::read()?;
    let disk = change.target.find(&now.disks).ok_or_else(changed)?;
    let running = now.filesystem.running();
    let in_use = |path: &String| filesystem::holds(disk, path);
    if running.in_use.iter().any(in_use) {
        return Err(changed());
    }
    let hold = wipe::erase_confirmed(
        disk,
        |live, listed| confirmed(change, filesystem, live, listed),
        &[BOOT_START_MIB, SYSTEM_START_MIB],
    )?;
    write_table(change, disk, &hold)?;
    let system = part(change, &hold, change.layout.system)?;
    // An old signature that now lies in the new partition would pass for the work of somebody.
    command::run("wipefs", &["--all", &system])?;
    let boot = part(change, &hold, change.layout.boot)?;
    command::run("mkfs.vfat", &["-n", &change.boot_label, &boot])?;
    command::run("udevadm", &["settle"])?;
    command::run("sync", &[])?;
    Ok(hold.verify()?)
}

/// Look at the held drive once more, and read what the system uses now. An old copy on the drive is
/// one that the plan allowed: with any other contents than then, the drive is not the confirmed one.
fn confirmed(
    change: &Change,
    filesystem: Uuid,
    live: &Disk,
    listed: &[Disk],
) -> anima_os_disks::Result<Option<Running>> {
    let known = match change.target.state(&change.layout, live) {
        State::Before => true,
        State::Ours => new_drive::untouched(change, live, filesystem, false),
        State::Absent | State::Foreign => false,
    };
    if !known {
        return Ok(None);
    }
    let now = Filesystem::read(listed).map_err(|_| UNREADABLE)?;
    Ok((now.uuid == filesystem).then(|| now.running()))
}

/// Write the new partition table. Udev and others look at an erased drive at once, and the kernel
/// then calls it in use, so this waits and tries again. Each try is for the same held drive.
fn write_table(change: &Change, disk: &Disk, hold: &Hold) -> Result<()> {
    // The drive has nothing to wipe any more, and `sfdisk` must not decide about that itself.
    // `--lock` keeps udev away meanwhile. It does not wait for another program that has the drive,
    // because nothing would end that wait.
    let quiet = ["--quiet", "--lock=nonblock", "--wipe", "never"];
    let arguments = [
        quiet.as_slice(),
        &["--wipe-partitions", "never", &disk.path],
    ]
    .concat();
    let mut tries = 1;
    loop {
        command::run("udevadm", &["settle"])?;
        hold.verify()?;
        let listed = disks::scan()?;
        let live = change.target.find(&listed).ok_or_else(changed)?;
        let state = change.target.state(&change.layout, live);
        if !hold.is(live) || !matches!(state, State::Before | State::Ours) {
            return Err(changed());
        }
        let written = running::run_with_input("sfdisk", &arguments, &change.layout.script())
            .and_then(|()| command::run("udevadm", &["settle"]))
            .and_then(|()| disks::partitions(disk, 2).map(drop));
        match written {
            Ok(()) => return Ok(()),
            Err(error) if tries == TABLE_TRIES => return Err(error.into()),
            Err(error) => eprintln!("anima-os-storage: the new table, try {tries}: {error}"),
        }
        tries += 1;
        thread::sleep(TABLE_PAUSE);
    }
}

/// The path of a new partition, when the held drive is still the confirmed one and has it.
fn part(change: &Change, hold: &Hold, id: Uuid) -> Result<String> {
    for _ in 0..20 {
        let disks = disks::scan()?;
        let disk = change.target.find(&disks).ok_or_else(changed)?;
        hold.verify()?;
        if hold.is(disk) && change.target.state(&change.layout, disk) == State::Ours {
            let part = new_drive::partition(disk, id).ok_or_else(changed)?;
            return Ok(part.path.clone());
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err(changed())
}

/// Hold the drive again, possibly after a restart, and clear what an earlier try left in the new
/// system partition.
pub fn ready(change: &Change, filesystem: Uuid) -> Result<(Hold, String)> {
    let now = Now::read()?;
    let disk = change.target.find(&now.disks).ok_or_else(changed)?;
    let hold = Hold::open(disk, false)?;
    // A list that was read under the hold.
    let listed = disks::scan()?;
    let live = change.target.find(&listed).ok_or_else(changed)?;
    if !hold.is(live) || !new_drive::untouched(change, live, filesystem, true) {
        return Err(changed());
    }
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
