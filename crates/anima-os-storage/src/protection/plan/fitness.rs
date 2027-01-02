//! Whether the drive that a person chose may be erased at all.
use anima_os_disks::{
    condition::Health,
    disks::Disk,
    release::{Verdict, erasable},
    unfinished,
};

use super::{
    super::{
        filesystem,
        new_drive::{self, State},
        record::Kind,
        refusal::Refusal,
    },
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
const OTHER_PAIR: Refusal = Refusal::new(
    "other-server-pair",
    "This drive is one of two system drives of another Anima OS installation. Erasing it can destroy the files of that one. When nobody needs them any more, empty this drive on another computer first.",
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

pub fn check(kind: Kind, wanted: &Disk, facts: &Facts) -> Result<(), Refusal> {
    suitable(kind, wanted, facts)?;
    no_other_copy(wanted, facts)
}

fn suitable(kind: Kind, wanted: &Disk, facts: &Facts) -> Result<(), Refusal> {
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
    // The drive that comes back to its place still has the filesystem of the running system.
    let rest = (kind == Kind::Replace || left_by_a_job(wanted, facts))
        .then(|| erasable::beside_old_copy(wanted, &facts.disks, &facts.filesystem.running()))
        .flatten();
    let wanted = rest.as_ref().unwrap_or(wanted);
    if erasable::in_a_set(wanted) {
        return Err(POOL);
    }
    if is_of_another_pair(wanted, facts) {
        return Err(OTHER_PAIR);
    }
    if !wanted.linked.is_empty() || erasable::shares_a_pool(wanted, &facts.expected) {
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

/// The last job failed after it had begun to fill this drive, and nobody used the drive since.
fn left_by_a_job(wanted: &Disk, facts: &Facts) -> bool {
    facts.unfinished.as_ref().is_some_and(|change| {
        change.target.state(&change.layout, wanted) == State::Ours
            && new_drive::untouched(change, wanted, facts.filesystem.uuid, false)
    })
}

fn is_of_another_pair(disk: &Disk, facts: &Facts) -> bool {
    let several = facts
        .expected
        .get(&disk.path)
        .is_some_and(|&count| count > 1);
    (several
        && disk.fstype.as_deref() == Some("btrfs")
        && disk.label.as_deref() == Some("ANIMA_OS")
        && !drives::holds(disk, &facts.filesystem.uuid.to_string()))
        || disk
            .children()
            .iter()
            .any(|child| is_of_another_pair(child, facts))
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
