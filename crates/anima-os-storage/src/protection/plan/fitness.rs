//! Whether the drive that a person chose may be erased at all.
use anima_os_disks::{condition::Health, disks::Disk, release::Verdict, unfinished};

use super::{
    super::{filesystem, refusal::Refusal},
    Facts,
};
use crate::drives;

const SYSTEM: Refusal = Refusal::new("system-drive", "This drive holds the running system.");
const IN_USE: Refusal = Refusal::new("in-use", "This drive is in use. Stop what uses it first.");
const DATA: Refusal = Refusal::new("data-volume", "This drive is a data volume of this server.");
const POOL: Refusal = Refusal::new(
    "pool-member",
    "This drive belongs to a set of drives (LVM, RAID or ZFS). Remove it from that set first.",
);
const FAILING: Refusal = Refusal::new(
    "drive-failing",
    "This drive says that it fails. Use another one.",
);
const UNSUITABLE: Refusal = Refusal::new(
    "unsuitable-drive",
    "The system cannot use this drive. It must be a fixed internal drive of at least 32 GiB.",
);
const OLD_COPY: Refusal = Refusal::new(
    "old-copy-connected",
    "Another connected drive holds an old copy of the system. Disconnect it first, or choose it.",
);

pub fn check(wanted: &Disk, facts: &Facts) -> Result<(), Refusal> {
    suitable(wanted, facts)?;
    no_other_copy(wanted, facts)
}

fn suitable(wanted: &Disk, facts: &Facts) -> Result<(), Refusal> {
    let system = facts
        .filesystem
        .members
        .iter()
        .filter(|member| member.working)
        .filter_map(|member| member.path.as_deref())
        .any(|path| filesystem::holds(wanted, path));
    if system {
        return Err(SYSTEM);
    }
    if facts
        .volumes
        .iter()
        .any(|volume| drives::holds(wanted, &volume.uuid.to_string()))
    {
        return Err(DATA);
    }
    if wanted.mounted() {
        return Err(IN_USE);
    }
    if facts.wanted == Health::Replace || wanted.health.failure.is_some() {
        return Err(FAILING);
    }
    if belongs_to_a_set(wanted) || !wanted.linked.is_empty() {
        return Err(POOL);
    }
    match wanted.verdict() {
        Verdict::Ready => Ok(()),
        // What an earlier job left half done may be erased again.
        Verdict::NeedsRelease(_) if unfinished::detected(wanted) => Ok(()),
        Verdict::NeedsRelease(_) => Err(IN_USE),
        Verdict::Excluded(_) => Err(UNSUITABLE),
    }
}

/// The new drive gets the number of the missing one, and an old copy has that number too. The next
/// start could not tell them apart.
fn no_other_copy(wanted: &Disk, facts: &Facts) -> Result<(), Refusal> {
    let uuid = facts.filesystem.uuid.to_string();
    let used = |disk: &Disk| {
        let mut working = facts.filesystem.working();
        working.any(|member| {
            let path = member.path.as_deref();
            path.is_some_and(|path| filesystem::holds(disk, path))
        })
    };
    let other = facts
        .disks
        .iter()
        .any(|disk| disk.path != wanted.path && drives::holds(disk, &uuid) && !used(disk));
    if other { Err(OLD_COPY) } else { Ok(()) }
}

/// Erasing one drive of a set can destroy files on the others.
fn belongs_to_a_set(disk: &Disk) -> bool {
    !matches!(disk.kind.as_str(), "disk" | "part")
        || matches!(
            disk.fstype.as_deref(),
            Some("LVM2_member" | "linux_raid_member" | "zfs_member" | "bcache" | "drbd")
        )
        || disk.children().iter().any(belongs_to_a_set)
}
