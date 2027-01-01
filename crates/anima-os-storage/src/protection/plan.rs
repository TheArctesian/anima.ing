//! Which drive may be erased for the mirror, and what a person must know before. Pure.
pub mod apply;
mod fitness;
pub mod space;
pub mod survey;
#[cfg(test)]
mod tests;
pub mod token;

use anima_os_disks::{condition::Health, disks::Disk, release::erasable::Expected};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    filesystem::{self, Filesystem, Member},
    new_drive::{self, Target},
    record::{Change, Kind, Recorded},
    refusal::Refusal,
    reports::Chunks,
    start::Start,
};
use crate::{Volume, drives};
use space::Pair;

/// Everything that was read for one plan.
pub struct Facts {
    pub disks: Vec<Disk>,
    pub volumes: Vec<Volume>,
    pub start: Start,
    /// The running system mounts only what the start rule chose.
    pub rule: bool,
    pub filesystem: Filesystem,
    pub chunks: Chunks,
    /// The health of the wanted drive, and the worst one of the drives in use.
    pub wanted: Health,
    pub in_use: Health,
    pub recorded: Vec<Recorded>,
    /// The loader did not say from which drive this start came.
    pub no_loader_word: bool,
    /// The drives that each Btrfs filesystem on the wanted drive was made of.
    pub expected: Expected,
    /// What the last job did to its new drive, when it failed.
    pub unfinished: Option<Change>,
}

/// What the plan depends on. An equal one must be made again directly before the job starts.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Basis {
    pub target: Target,
    pub filesystem: Uuid,
    /// The number of each member and whether it works.
    members: Vec<(u64, bool)>,
    pub replaces: Option<u64>,
    /// The boot label that the working drive does not use.
    pub boot_label: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Draft {
    pub basis: Basis,
    pub system_mib: u64,
    pub room: Pair,
    pub holds: Holds,
    pub warnings: Vec<&'static str>,
}

/// What the erase destroys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Holds {
    Nothing,
    OldCopy,
    AnotherInstallation,
    Files,
}

const UNKNOWN: Refusal = Refusal::new(
    "unknown-drive",
    "This drive is not connected. Read the drives again.",
);
const NO_SERIAL: Refusal = Refusal::new(
    "no-serial",
    "This drive reports no serial number, so it cannot be told apart from another one.",
);
const SAME_SERIAL: Refusal = Refusal::new(
    "same-serial",
    "Two drives report the same serial number. Disconnect one of them.",
);
const SYSTEM_FAILING: Refusal = Refusal::new(
    "system-drive-failing",
    "The system drive says that it fails. Make a backup before anything else.",
);
const ENCRYPTED: Refusal = Refusal::new(
    "encrypted",
    "An encrypted installation cannot use two drives yet.",
);
const NO_RULE: Refusal = Refusal::new(
    "no-start-rule",
    "This system cannot start from two drives yet. Update it and restart first.",
);
const NO_LOADER_WORD: Refusal = Refusal::new(
    "no-loader-word",
    "This computer does not tell the system from which drive it started, so it could not start with two drives.",
);
const ALREADY: Refusal = Refusal::new("already-two-drives", "The system already uses two drives.");
const NOT_TWO: Refusal = Refusal::new(
    "one-drive",
    "The system uses one drive. Turn on protection instead.",
);
const COMPLETE: Refusal = Refusal::new("nothing-missing", "No drive is missing.");
const LAYOUT: Refusal = Refusal::new(
    "unknown-layout",
    "The drives of the system are not in a state that this program knows.",
);
const TOO_SMALL: Refusal = Refusal::new("too-small", "This drive is too small.");

pub fn draft(kind: Kind, id: &str, facts: &Facts) -> Result<Draft, Refusal> {
    let source = source(kind, facts)?;
    if kind == Kind::Protect && facts.no_loader_word {
        return Err(NO_LOADER_WORD);
    }
    let wanted = wanted(id, facts)?;
    fitness::check(kind, wanted, facts)?;
    if kind == Kind::Protect && facts.in_use == Health::Replace {
        return Err(SYSTEM_FAILING);
    }
    let missing = facts.filesystem.missing().next();
    let at_least = missing.map_or(Ok(0), |member| size(member, &facts.recorded))?;
    let system_mib = space::system_mib(wanted.size, at_least).ok_or(TOO_SMALL)?;
    let room = space::pair(source.bytes, space::bytes(system_mib));
    if !space::fits(facts.chunks.used, room.usable) {
        return Err(TOO_SMALL);
    }
    let holds = holds(wanted, facts);
    Ok(Draft {
        basis: Basis {
            target: Target::of(wanted).ok_or(NO_SERIAL)?,
            filesystem: facts.filesystem.uuid,
            members: facts
                .filesystem
                .members
                .iter()
                .map(|member| (member.devid, member.working))
                .collect(),
            replaces: missing.map(|member| member.devid),
            boot_label: boot_label(source, &facts.disks)?,
        },
        system_mib,
        warnings: warnings(holds, wanted, facts, &room),
        room,
        holds,
    })
}

/// The one member that works and holds the files.
fn source(kind: Kind, facts: &Facts) -> Result<&Member, Refusal> {
    if !facts.rule || matches!(facts.start, Start::Unknown | Start::Stopped) {
        return Err(NO_RULE);
    }
    let all = facts.filesystem.members.len();
    let mut working = facts.filesystem.working();
    let (first, second) = (working.next(), working.next());
    match (kind, all, first, second) {
        (_, _, Some(source), None) if encrypted(source, &facts.disks) => Err(ENCRYPTED),
        (Kind::Protect, 1, Some(source), None) | (Kind::Replace, 2, Some(source), None) => {
            Ok(source)
        }
        (Kind::Protect, 2.., ..) => Err(ALREADY),
        (Kind::Replace, 1, ..) => Err(NOT_TWO),
        (Kind::Replace, 2, Some(_), Some(_)) => Err(COMPLETE),
        _ => Err(LAYOUT),
    }
}

fn encrypted(member: &Member, disks: &[Disk]) -> bool {
    fn plain(disk: &Disk, path: &str) -> bool {
        matches!(disk.kind.as_str(), "disk" | "part")
            && (disk.path == path || disk.children().iter().any(|child| plain(child, path)))
    }
    let path = member.path.as_deref().unwrap_or_default();
    !disks.iter().any(|disk| plain(disk, path))
}

fn wanted<'a>(id: &str, facts: &'a Facts) -> Result<&'a Disk, Refusal> {
    let mut named = facts
        .disks
        .iter()
        .filter(|disk| drives::is_drive(disk) && drives::drive_id(disk) == id);
    let wanted = named.next().ok_or(UNKNOWN)?;
    let serial = new_drive::serial(wanted).ok_or(NO_SERIAL)?;
    let same = facts
        .disks
        .iter()
        .filter(|disk| disk.kind == "disk" && new_drive::serial(disk) == Some(serial));
    if same.count() > 1 {
        return Err(SAME_SERIAL);
    }
    Ok(wanted)
}

/// A missing member does not tell its size, so the one written down at the start counts.
fn size(missing: &Member, recorded: &[Recorded]) -> Result<u64, Refusal> {
    let recorded = recorded
        .iter()
        .find(|member| member.devid == missing.devid)
        .map_or(0, |member| member.bytes);
    match recorded.max(missing.bytes) {
        0 => Err(LAYOUT),
        bytes => Ok(bytes),
    }
}

fn holds(wanted: &Disk, facts: &Facts) -> Holds {
    if drives::holds(wanted, &facts.filesystem.uuid.to_string()) {
        Holds::OldCopy
    } else if wanted.labeled() {
        Holds::AnotherInstallation
    } else if wanted.fstype.is_some() || !wanted.children().is_empty() {
        Holds::Files
    } else {
        Holds::Nothing
    }
}

fn warnings(holds: Holds, wanted: &Disk, facts: &Facts, room: &Pair) -> Vec<&'static str> {
    let health = facts.wanted;
    let mut found = Vec::new();
    if matches!(facts.in_use, Health::Replace | Health::Watch) {
        found.push("system-drive-failing");
    }
    // The old copy can be the only good one of a file that the drive in use cannot read any more.
    if holds == Holds::OldCopy {
        found.push("another-drive-is-safer");
        if has_more_than_a_copy(wanted, facts) {
            found.push("more-than-a-copy");
        }
    }
    if holds == Holds::AnotherInstallation {
        found.push("another-installation");
    }
    if health == Health::Unknown {
        found.push("health-unknown");
    }
    if health == Health::Watch {
        found.push("health-watch");
    }
    if room.unused > 0 {
        found.push("space-unused");
    }
    found
}

/// Besides the two partitions of the old copy, somebody put others on the drive.
fn has_more_than_a_copy(wanted: &Disk, facts: &Facts) -> bool {
    let system = facts.filesystem.uuid.to_string();
    let boot = boot_partition(wanted).map(|part| &part.path);
    wanted
        .children()
        .iter()
        .any(|part| !drives::holds(part, &system) && Some(&part.path) != boot)
}

/// The two boot partitions must never have the same label.
fn boot_label(source: &Member, disks: &[Disk]) -> Result<String, Refusal> {
    let path = source.path.as_deref().unwrap_or_default();
    let used = disks
        .iter()
        .find(|disk| filesystem::holds(disk, path))
        .and_then(boot_partition)
        .and_then(|part| part.label.as_deref());
    match used {
        Some("ANIMA_EFI") => Ok("ANIMA_EFI2".to_owned()),
        Some("ANIMA_EFI2") => Ok("ANIMA_EFI".to_owned()),
        _ => Err(LAYOUT),
    }
}

/// The boot partition of a drive, by the same rule as the start.
pub fn boot_partition(disk: &Disk) -> Option<&Disk> {
    disk.children().iter().find(|part| {
        part.kind == "part"
            && part.fstype.as_deref() == Some("vfat")
            && matches!(part.label.as_deref(), Some("ANIMA_EFI" | "ANIMA_EFI2"))
    })
}
