//! Erase a confirmed disk: stop its old layers, clear the signatures of its old
//! partitions, then clear its tables while the disk is held.
use crate::{
    Error, Result, command,
    disks::{self, Disk},
    hold::Hold,
    release::{self, Verdict},
};

/// Only the complete reviewed set may stop old volumes. Recheck all members
/// before writing even the first partition table.
///
/// # Errors
/// A disk changed since the review, or an old volume cannot be stopped.
pub fn prepare(system: &Disk, data: &[Disk]) -> Result<()> {
    let devices = disks::inventory()?;
    let current = disks::validate_all(system, data, &devices)?;
    release::authorize(&current, std::iter::once(system).chain(data))?;
    if current
        .iter()
        .any(|d| matches!(d.verdict(), Verdict::NeedsRelease(_)))
    {
        release::stop(&current)?;
        command::run("udevadm", &["settle"])?;
    }
    let stopped = disks::scan()?;
    for disk in disks::validate_all(system, data, &stopped)? {
        ready(disk)?;
        Hold::open(disk, true)?;
    }
    Ok(())
}

fn ready(disk: &Disk) -> Result<()> {
    if disk.verdict() != Verdict::Ready {
        return Err(Error::Refused(
            "Old volumes on the selected disk are still active; installation stopped.",
        ));
    }
    Ok(())
}

/// Returns the disk, still held, with no table and no old signature.
/// `later_starts_mib` are the partition starts of the table that follows.
///
/// # Errors
/// The disk changed since the review, is in use, or cannot be written.
pub fn erase(selected: &Disk, labels: bool, later_starts_mib: &[u64]) -> Result<Hold> {
    let devices = disks::scan()?;
    let current = disks::validate(selected, &devices, labels)?;
    ready(current)?;
    let hold = Hold::open(selected, false)?;
    // The old partitions go first: an old signature at a new partition start
    // would be found again after the table is written.
    for part in current.children().iter().filter(|part| part.kind == "part") {
        hold.verify()?;
        command::run("wipefs", &["--all", &part.path])?;
    }
    // An exclusive open fails if anything still holds the disk or a partition.
    let exclusive = Hold::open(selected, true)?;
    // The identity must still hold after the hold, which matters most for a disk with no serial.
    ready(disks::validate(selected, &disks::scan()?, labels)?)?;
    exclusive.zero(later_starts_mib)?;
    drop(exclusive);
    hold.verify()?;
    command::run("wipefs", &["--all", &selected.path])?;
    hold.verify()?;
    Ok(hold)
}
