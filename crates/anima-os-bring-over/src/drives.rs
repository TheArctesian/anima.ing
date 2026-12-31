//! The drives that files can come from: never one that this server uses itself.
use std::{collections::BTreeSet, path::Path};

use anima_os_disks::disks::Disk;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Error, Result, private};

mod device;
mod marks;
mod mount;

pub use device::answers;
pub use mount::open;

/// The small start partition of a drive.
const START_PARTITION: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
const VOLUMES: &str = "/persist/data-volumes.json";
const BACKUP: &str = "/persist/anima-backup/config.json";

/// One file system on a drive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Drive {
    /// The identifier of the file system.
    pub id: Option<String>,
    pub name: String,
    pub filesystem: Option<String>,
    pub bytes: u64,
    pub model: Option<String>,
    pub usable: bool,
    pub reason: Option<&'static str>,
    /// The device, for the mount only.
    #[serde(skip)]
    pub device: String,
}

/// The file systems that this server uses for its volumes and its backups.
///
/// # Errors
/// A record is damaged. An unknown answer must not offer the drive.
pub fn reserved() -> Result<BTreeSet<String>> {
    reserved_in(Path::new(VOLUMES), Path::new(BACKUP))
}

#[derive(Deserialize)]
struct Volume {
    uuid: Uuid,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Backup {
    places: Vec<BackupPlace>,
    #[serde(default)]
    forgotten: Vec<BackupPlace>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupPlace {
    file_system: String,
}

fn reserved_in(volumes: &Path, backup: &Path) -> Result<BTreeSet<String>> {
    let volumes: Vec<Volume> = private::read(volumes)?.unwrap_or_default();
    let backup: Backup = private::read(backup)?.unwrap_or_default();
    let places = backup.places.into_iter().chain(backup.forgotten);
    Ok(volumes
        .into_iter()
        .map(|volume| volume.uuid.to_string())
        .chain(places.map(|place| place.file_system))
        .collect())
}

fn all(disk: &Disk) -> Vec<&Disk> {
    let below = disk.children().iter().flat_map(all);
    std::iter::once(disk).chain(below).collect()
}

/// Every file system on a drive that this server does not use.
#[must_use]
pub fn offered(disks: &[Disk], reserved: &BTreeSet<String>) -> Vec<Drive> {
    let every: Vec<&Disk> = disks.iter().flat_map(all).collect();
    // A file system over several drives shows its mount at one of them only.
    let mounted = every.iter().filter(|part| {
        let mounts = part.mountpoints.iter().flatten().flatten();
        mounts.count() > 0
    });
    let used: BTreeSet<&str> = mounted
        .filter_map(|part| part.uuid.as_deref())
        .chain(reserved.iter().map(String::as_str))
        .collect();
    let ours = |disk: &Disk| {
        let known = |part: &&Disk| part.uuid.as_deref().is_some_and(|uuid| used.contains(uuid));
        disk.mounted() || disk.labeled() || all(disk).iter().any(known)
    };
    let mut drives: Vec<Drive> = Vec::new();
    for disk in disks.iter().filter(|disk| is_drive(disk) && !ours(disk)) {
        for found in on_drive(disk) {
            let twin = |other: &&mut Drive| other.id.is_some() && other.id == found.id;
            if let Some(other) = drives.iter_mut().find(twin) {
                other.usable = false;
                other.reason = Some("Its files are on several drives. Connect only one copy.");
            } else {
                drives.push(found);
            }
        }
    }
    drives
}

/// The drive with the file system `id`, when files can be copied from it.
///
/// # Errors
/// It is not there, this server uses it, or its format is not known.
pub fn choose(disks: &[Disk], reserved: &BTreeSet<String>, id: &str) -> Result<Drive> {
    let mut offered = offered(disks, reserved).into_iter();
    let found = offered.find(|drive| drive.id.as_deref() == Some(id));
    found.filter(|drive| drive.usable).ok_or(Error::NotFound(
        "This drive is not connected or cannot be used.",
    ))
}

fn is_drive(disk: &Disk) -> bool {
    let name = disk.path.strip_prefix("/dev/").unwrap_or_default();
    let memory = ["zram", "ram", "nbd", "fd", "loop"];
    disk.kind == "disk" && disk.size > 0 && !memory.iter().any(|kind| name.starts_with(kind))
}

fn on_drive(disk: &Disk) -> Vec<Drive> {
    let holds_files = |part: &&Disk| {
        part.fstype.as_deref().is_some_and(|kind| kind != "swap")
            && part.children().is_empty()
            && part.parttype.as_deref() != Some(START_PARTITION)
    };
    let parts = all(disk);
    let found: Vec<_> = parts.iter().copied().filter(holds_files).collect();
    if found.is_empty() {
        return vec![seen(disk, disk)];
    }
    found.into_iter().map(|part| seen(disk, part)).collect()
}

fn seen(disk: &Disk, part: &Disk) -> Drive {
    let text = |text: &Option<String>| {
        let text = text.as_deref().map(str::trim);
        text.filter(|text| !text.is_empty()).map(str::to_owned)
    };
    let model = text(&disk.model);
    let reason = match part.fstype.as_deref() {
        None => Some("The drive has no files that this server can read."),
        Some("crypto_LUKS" | "BitLocker") => Some("The drive is encrypted."),
        Some(kind) if !mount::known(kind) => Some("This server cannot read this format."),
        Some(_) if part.uuid.is_none() => Some("The drive has no identifier."),
        Some(_) => None,
    };
    Drive {
        id: part.uuid.clone(),
        name: text(&part.label)
            .or_else(|| model.clone())
            .unwrap_or_else(|| "Drive".into()),
        filesystem: part.fstype.clone(),
        bytes: part.size,
        model,
        usable: reason.is_none(),
        reason,
        device: part.path.clone(),
    }
}

#[cfg(test)]
mod tests;
