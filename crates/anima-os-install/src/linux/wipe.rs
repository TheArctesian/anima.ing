//! Erase a confirmed disk: stop its old layers, clear the signatures of its old
//! partitions, then clear its tables while the disk is held.
use super::{
    Error, Result, command,
    disks::{self, Disk},
    hold::Hold,
    release::{self, Verdict},
};

/// Returns the disk, still held, with no table and no old signature.
/// `later_starts_mib` are the partition starts of the table that follows.
pub fn erase(selected: &Disk, labels: bool, later_starts_mib: &[u64]) -> Result<Hold> {
    let devices = disks::inventory()?;
    disks::validate(selected, &devices, labels)?;
    let current = find(selected, &devices)?;
    if matches!(current.verdict(), Verdict::NeedsRelease(_)) {
        release::stop(current)?;
    }
    let devices = disks::inventory()?;
    disks::validate(selected, &devices, labels)?;
    let current = find(selected, &devices)?;
    if current.verdict() != Verdict::Ready {
        return Err(Error::Refused(
            "Old volumes on the selected disk are still active; installation stopped.",
        ));
    }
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
    disks::validate(selected, &disks::inventory()?, labels)?;
    exclusive.zero(later_starts_mib)?;
    drop(exclusive);
    hold.verify()?;
    command::run("wipefs", &["--all", &selected.path])?;
    hold.verify()?;
    Ok(hold)
}

fn find<'a>(selected: &Disk, devices: &'a [Disk]) -> Result<&'a Disk> {
    devices
        .iter()
        .find(|disk| disk.identity() == selected.identity())
        .ok_or(Error::Refused(
            "Selected disk changed or became busy; review disk selection again.",
        ))
}
