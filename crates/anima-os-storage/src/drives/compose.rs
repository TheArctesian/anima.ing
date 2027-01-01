//! Join what the drives, the filesystems and the earlier reading say into one reading.
use anima_os_disks::{
    condition::{Condition, Health},
    disks::Disk,
    smart::{Outcome, Reading},
};
use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest as _, Sha256};
use std::fmt::Write as _;

use super::{Cover, Drive, DriveReport, LastTest, Protection, Role, cover, place::Place};
use crate::{btrfs::Errors, clock, protection::cover::Mirror};

/// After this long without an answer, an earlier good result says nothing about today.
const REMEMBERED: TimeDelta = TimeDelta::days(14);

pub fn reading(
    answers: Vec<(&Disk, Outcome)>,
    place: &Place,
    before: Option<&DriveReport>,
    now: DateTime<Utc>,
) -> DriveReport {
    let found: Vec<_> = answers
        .into_iter()
        .map(|(disk, outcome)| (present(disk, place), outcome, lasting_name(disk)))
        .collect();
    let ids: Vec<_> = found.iter().map(|(drive, _, _)| drive.id.clone()).collect();
    let mut drives = Vec::new();
    for (blank, outcome, lasting) in found {
        let errors = blank.errors;
        let earlier = before
            .filter(|_| lasting && ids.iter().filter(|id| **id == blank.id).count() == 1)
            .and_then(|report| only(&report.drives, &blank.id));
        let own = match outcome {
            Outcome::Read(reading) if !silences_failure(&reading, earlier) => {
                answered(blank, reading, now)
            }
            Outcome::Read(_) | Outcome::Asleep => remembered(blank, earlier, now),
        };
        drives.push(judged(own, errors));
    }
    drives.extend(place.absent_volumes().map(|volume| Drive {
        model: volume.model.clone(),
        serial: volume.serial.clone(),
        ..missing(identifier(
            volume.serial.as_deref(),
            &volume.uuid.to_string(),
            volume.model.as_deref(),
        ))
    }));
    drives.extend(place.absent_members().map(|(filesystem, member)| {
        let named = match place.name_of_missing(filesystem) {
            Some(known) => Drive {
                model: known.model.clone(),
                serial: known.serial.clone(),
                ..missing(identifier(
                    known.serial.as_deref(),
                    member,
                    known.model.as_deref(),
                ))
            },
            None => missing(identifier(None, &filesystem.uuid, Some(member))),
        };
        Drive {
            of_system: filesystem.role == Role::System,
            ..named
        }
    }));
    DriveReport {
        schema: 1,
        read_at: clock::text(now),
        read_only: false,
        protection: protection(place),
        drives,
    }
}

/// A drive with neither a serial nor a world-wide name is known only by its port.
fn lasting_name(disk: &Disk) -> bool {
    [&disk.serial, &disk.wwn]
        .into_iter()
        .flatten()
        .any(|name| !name.trim().is_empty())
}

/// Some USB bays all report one serial. Their results cannot be told apart, so none is used.
fn only<'a>(drives: &'a [Drive], id: &str) -> Option<&'a Drive> {
    let mut same = drives.iter().filter(|drive| drive.id == id);
    same.next().filter(|_| same.next().is_none())
}

/// The name of a connected drive in the reading, by which a plan asks for it.
pub fn drive_id(disk: &Disk) -> String {
    let fallback = disk.wwn.as_deref().unwrap_or(&disk.path);
    identifier(disk.serial.as_deref(), fallback, disk.model.as_deref())
}

fn present(disk: &Disk, place: &Place) -> Drive {
    Drive {
        id: drive_id(disk),
        model: disk.model.clone(),
        serial: disk.serial.clone(),
        bytes: Some(disk.size),
        role: place.role(disk),
        bus: disk.tran.clone(),
        errors: place.errors(disk),
        ..missing(String::new())
    }
}

fn missing(id: String) -> Drive {
    Drive {
        id,
        model: None,
        serial: None,
        bytes: None,
        role: Role::Missing,
        bus: None,
        health: Health::Missing,
        reason: Some("not-connected".to_owned()),
        health_at: None,
        temperature_c: None,
        wear_percent: None,
        errors: None,
        last_test: None,
        of_system: false,
    }
}

/// A name for the drive that does not reveal its serial and stays the same in another port.
fn identifier(serial: Option<&str>, fallback: &str, model: Option<&str>) -> String {
    let serial = serial.map(str::trim).filter(|serial| !serial.is_empty());
    let mut hash = Sha256::new();
    for part in [model.unwrap_or_default().trim(), serial.unwrap_or(fallback)] {
        hash.update(part.as_bytes());
        hash.update([0]);
    }
    hash.finalize()
        .iter()
        .take(8)
        .fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// A drive that said it fails and then stops answering has not recovered.
fn silences_failure(reading: &Reading, earlier: Option<&Drive>) -> bool {
    reading.condition.health == Health::Unknown
        && earlier.is_some_and(|earlier| earlier.health == Health::Replace)
}

fn answered(drive: Drive, reading: Reading, now: DateTime<Utc>) -> Drive {
    Drive {
        health: reading.condition.health,
        reason: reading.condition.reason,
        health_at: (reading.condition.health != Health::Unknown).then(|| clock::text(now)),
        temperature_c: reading.temperature,
        wear_percent: reading.wear_percent,
        last_test: reading.last_test.map(|test| LastTest {
            kind: test.kind,
            result: test.result,
            at: test
                .hours_ago
                .and_then(|hours| clock::hours_before(now, hours)),
        }),
        ..drive
    }
}

/// Keep what the drive last said. The temperature of then is not one of now.
fn remembered(drive: Drive, earlier: Option<&Drive>, now: DateTime<Utc>) -> Drive {
    let Some(earlier) = earlier.filter(|earlier| earlier.health_at.is_some()) else {
        return Drive {
            health: Health::Unknown,
            reason: Some("asleep".to_owned()),
            ..drive
        };
    };
    let recent = earlier
        .health_at
        .as_deref()
        .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
        .is_some_and(|at| now.signed_duration_since(at) < REMEMBERED);
    let stale = earlier.health == Health::Good && !recent;
    let condition = if stale {
        Condition::unknown("asleep")
    } else {
        Condition {
            health: earlier.health,
            reason: earlier.reason.clone(),
        }
    };
    Drive {
        health: condition.health,
        reason: condition.reason,
        health_at: earlier.health_at.clone(),
        wear_percent: earlier.wear_percent,
        last_test: earlier.last_test.clone(),
        ..drive
    }
}

fn judged(drive: Drive, errors: Option<Errors>) -> Drive {
    let seen = match errors {
        None => Condition::unknown("errors-unreadable"),
        Some(errors) if errors.corruption > 0 => Condition::new(Health::Watch, "damaged-data"),
        Some(errors) if errors.read > 0 || errors.write > 0 => {
            Condition::new(Health::Watch, "read-write-errors")
        }
        Some(_) => Condition::good(),
    };
    let condition = Condition {
        health: drive.health,
        reason: drive.reason.clone(),
    }
    .or_worse(seen);
    Drive {
        health: condition.health,
        reason: condition.reason,
        ..drive
    }
}

fn protection(place: &Place) -> Protection {
    let state = match (place.system(), &place.space) {
        (Some(members), Some(space)) => cover::cover(
            &place.standing,
            Mirror {
                members: members.len(),
                incomplete: space.missing || place.system_is_incomplete(),
                mirrored: space.mirrored,
            },
        ),
        _ => Cover::Unknown,
    };
    Protection {
        state,
        can_lose: u8::from(state == Cover::Protected),
    }
}
