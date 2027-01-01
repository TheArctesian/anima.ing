//! Erase a confirmed disk: stop its old layers, clear the signatures of its old
//! partitions, then clear its tables while the disk is held.
use crate::{
    Error, Result, command,
    disks::{self, Disk},
    hold::Hold,
    release::{
        self, Verdict,
        erasable::{self, Running},
    },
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

/// What the caller says of the disk after it was opened for the erase.
pub enum Confirmed {
    No,
    Yes,
    /// Also when it holds an old copy of this system that the system does not use.
    OldCopyOf(Running),
}

/// Erase a disk of a running system that a person confirmed. Nothing is written through a path:
/// the disk is opened for this program alone, and `confirmed` looks at the disk in a list that
/// is read after that open. An open for one program alone fails while the disk or a partition of it is in use.
///
/// Returns the disk, still held, with no table and no old signature.
///
/// # Errors
/// The disk changed, is in use, is not the confirmed one, or cannot be written.
pub fn erase_confirmed(
    selected: &Disk,
    confirmed: impl Fn(&Disk, &[Disk]) -> Result<Confirmed>,
    later_starts_mib: &[u64],
) -> Result<Hold> {
    let exclusive = Hold::open(selected, true)?;
    let hold = Hold::open(selected, false)?;
    let devices = disks::scan()?;
    let current = disks::validate(selected, &devices, false)?;
    ready(current)?;
    let starts = current
        .children()
        .iter()
        .map(start_of)
        .collect::<Result<Vec<_>>>()?;
    let free = match confirmed(current, &devices)? {
        Confirmed::No => {
            return Err(Error::Refused(
                "The drive is no longer the one that was confirmed; nothing was written to it.",
            ));
        }
        Confirmed::Yes => erasable::free(current, &devices, None),
        Confirmed::OldCopyOf(running) => erasable::free(current, &devices, Some(&running)),
    };
    if !free {
        return Err(Error::Refused(
            "The drive is in use or belongs to other drives; nothing was written to it.",
        ));
    }
    exclusive.zero_table()?;
    for start in starts {
        exclusive.zero_start(start)?;
    }
    exclusive.zero(later_starts_mib)?;
    drop(exclusive);
    hold.verify()?;
    Ok(hold)
}

/// Where a partition begins, in bytes. The kernel counts in units of 512 on every disk.
fn start_of(part: &Disk) -> Result<u64> {
    let number = part.number.as_deref().unwrap_or_default();
    std::fs::read_to_string(format!("/sys/dev/block/{number}/start"))?
        .trim()
        .parse::<u64>()
        .ok()
        .and_then(|units| units.checked_mul(512))
        .ok_or(Error::Refused("A partition of the disk cannot be read."))
}
