//! Every drive of this computer: what it is used for, its health and the errors seen on it.
mod compose;
mod place;
#[cfg(test)]
mod tests;
mod watch;

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use anima_os_disks::{
    condition::Health,
    disks::{self, Disk},
    smart::{self, Kind, Outcome, TestResult},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(crate) use compose::drive_id;
pub(crate) use place::{holds, is_drive};
pub use watch::watch_drives;

use crate::{
    Error, PERSIST, RECORD_NAME, Result, VOLUME_MOUNTS,
    btrfs::{self, Errors, Members},
    protection::{
        cover::{self, Cover, Standing},
        filesystem::Filesystem as Mirror,
        record::{self, Recorded},
    },
    records, saved,
};
use place::{Filesystem, Place};

/// The whole reading ends before the time limit of its service in `os/modules/drives.nix`, so one
/// stuck drive cannot keep the others from being saved.
const WHOLE_READING: Duration = Duration::from_secs(120);
const ONE_COMMAND: Duration = Duration::from_secs(10);

/// The time that is left for all commands of one reading together.
struct Deadline(Instant);

impl Deadline {
    fn after(limit: Duration) -> Self {
        Self(Instant::now() + limit)
    }

    /// The limit of the next command, which is zero when no time is left.
    fn next(&self) -> Duration {
        self.0
            .saturating_duration_since(Instant::now())
            .min(ONE_COMMAND)
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveReport {
    schema: u8,
    read_at: String,
    /// The kernel stopped all writes to the system drive, and only a restart ends that.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    read_only: bool,
    protection: Protection,
    drives: Vec<Drive>,
}

impl DriveReport {
    /// Without writes nothing is repaired, and no second copy is kept up.
    fn when(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        let state = self.protection.state;
        if read_only && !matches!(state, Cover::None | Cover::Choose | Cover::Unknown) {
            self.protection = Protection {
                state: Cover::Degraded,
                can_lose: 0,
            };
        }
        self
    }
}

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Protection {
    state: Cover,
    /// How many more drives may fail before data is lost.
    can_lose: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Drive {
    id: String,
    model: Option<String>,
    serial: Option<String>,
    bytes: Option<u64>,
    role: Role,
    bus: Option<String>,
    health: Health,
    reason: Option<String>,
    /// When the drive itself last answered. It is older than the reading for a sleeping drive.
    health_at: Option<String>,
    temperature_c: Option<i64>,
    wear_percent: Option<u64>,
    errors: Option<Errors>,
    last_test: Option<LastTest>,
    /// Of a missing drive: it held one of the two copies of the system. A missing data volume has
    /// the same role and not this.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    of_system: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    System,
    Data,
    Unused,
    Missing,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct LastTest {
    kind: Kind,
    result: TestResult,
    at: Option<String>,
}

/// Read every drive now, without waking one that sleeps.
///
/// # Errors
/// The caller is not root, the drives or the volume record cannot be listed, or no drive can be
/// named as the one that holds the system.
pub fn drives() -> Result<DriveReport> {
    crate::require_root("Reading drives needs local root authority.")?;
    let volumes =
        records::read(&std::path::Path::new(PERSIST).join(RECORD_NAME))?.unwrap_or_default();
    let deadline = Deadline::after(WHOLE_READING);
    let disks = disks::scan_within(deadline.next())?;
    // A damaged earlier reading only loses what was known about a sleeping drive.
    let before = saved::read::<DriveReport>(saved::HEALTH).ok().flatten();
    let filesystems = filesystems(
        &disks,
        &volumes,
        |mount| btrfs::uuid(mount, deadline.next()).ok(),
        |mount| btrfs::members(mount, deadline.next()).ok(),
    )?;
    let place = Place {
        disks: &disks,
        volumes: &volumes,
        filesystems: &filesystems,
        space: btrfs::space(PERSIST, deadline.next()).ok(),
        standing: cover::standing(),
        in_use: Mirror::read_within(&disks, deadline.next())
            .map_or_default(|mirror| mirror.running().in_use),
        // Without the record a missing drive has no name, and nothing else changes.
        recorded: record::mirror().ok().flatten().unwrap_or_default(),
    };
    let answers = answers(&disks, &deadline, smart::read);
    let report = compose::reading(answers, &place, before.as_ref(), chrono::Utc::now());
    Ok(report.when(crate::read_only()))
}

/// Ask each drive in turn. One that gets no time is still in the reading, as timed out.
fn answers<'a>(
    disks: &'a [Disk],
    deadline: &Deadline,
    read: impl Fn(&Disk, Duration) -> Outcome,
) -> Vec<(&'a Disk, Outcome)> {
    disks
        .iter()
        .filter(|disk| place::is_drive(disk))
        .map(|disk| (disk, read(disk, deadline.next())))
        .collect()
}

/// The reading of a server that cannot write.
const KEPT: &str = "drive-health.json";

/// Read every drive now and keep the result for the page.
///
/// # Errors
/// The reading or the write fails.
pub fn save_drives() -> Result<DriveReport> {
    let drives = drives()?;
    let Err(error) = saved::write(saved::HEALTH, &drives) else {
        return Ok(drives);
    };
    let drives = drives.when(crate::read_only());
    if !drives.read_only {
        return Err(error);
    }
    saved::keep_for_this_start(KEPT, &drives)?;
    Ok(drives)
}

/// The last kept reading, and whether the server can write now.
///
/// # Errors
/// The caller is not root, or the kept file is damaged.
pub fn saved_drives() -> Result<Option<DriveReport>> {
    crate::require_root("Reading drives needs local root authority.")?;
    let report = match saved::kept_for_this_start(KEPT)? {
        Some(report) => Some(report),
        None => saved::read::<DriveReport>(saved::HEALTH)?,
    };
    Ok(report.map(|report| report.when(crate::read_only())))
}

/// What each drive last said about itself, by its name in the reading.
pub(crate) fn saved_health() -> BTreeMap<String, Health> {
    let kept = saved::read::<DriveReport>(saved::HEALTH).ok().flatten();
    kept.into_iter()
        .flat_map(|report| report.drives)
        .map(|drive| (drive.id, drive.health))
        .collect()
}

/// The filesystems of Anima OS. Without the one of the system, its drives would read as unused, so
/// the reading fails instead and the kept one goes stale.
fn filesystems(
    disks: &[Disk],
    volumes: &[crate::Volume],
    mounted: impl Fn(&str) -> Option<Uuid>,
    members: impl Fn(&str) -> Option<Members>,
) -> Result<Vec<Filesystem>> {
    let system = mounted(PERSIST)
        .map(|uuid| uuid.to_string())
        .filter(|uuid| disks.iter().any(|disk| place::holds(disk, uuid)))
        .or_else(|| place::mounted_at(disks, PERSIST).map(str::to_owned))
        .ok_or(Error::Refused("The system drive could not be identified."))?;
    let system = Filesystem {
        uuid: system,
        role: Role::System,
        members: members(PERSIST),
    };
    let data = volumes.iter().map(|volume| {
        let mount = format!("{VOLUME_MOUNTS}/{}", volume.uuid);
        let here = mounted(&mount) == Some(volume.uuid);
        Filesystem {
            uuid: volume.uuid.to_string(),
            role: Role::Data,
            members: here.then(|| members(&mount)).flatten(),
        }
    });
    Ok(std::iter::once(system).chain(data).collect())
}
