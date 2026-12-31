use super::{Error, Result, persist, progress};
use anima_os_disks::{
    command,
    disks::{self, Disk},
    wipe,
};
use anima_os_storage::{RECORD_NAME, Volume};
use std::{collections::HashMap, path::Path};
use uuid::Uuid;

/// Remove stale boot labels before creating the system filesystems. Keep
/// the new UUIDs so each data drive is formatted exactly once.
pub fn replace_old_systems(data: &[Disk]) -> Result<HashMap<String, Volume>> {
    let mut early = HashMap::new();
    for disk in data.iter().filter(|disk| disk.labeled()) {
        progress("Preparing selected data volume", 0.1);
        early.insert(disk.path.clone(), format_disk(disk)?);
    }
    if !early.is_empty() {
        command::run("udevadm", &["settle"])?;
    }
    Ok(early)
}

pub fn prepare(
    selected: &[Disk],
    destination: &Path,
    mut early: HashMap<String, Volume>,
) -> Result<()> {
    let mut volumes = Vec::new();
    for device in selected {
        let volume = if let Some(volume) = early.remove(&device.path) {
            let parts = disks::partitions(device, 1)?;
            if volume_uuid(&parts[0])? != volume.uuid {
                return Err(Error::Refused(
                    "A prepared data volume changed during installation.",
                ));
            }
            volume
        } else {
            progress("Preparing selected data volume", 0.5);
            format_disk(device)?
        };
        volumes.push(volume);
    }
    persist::private_write(
        &destination.join(RECORD_NAME),
        &serde_json::to_vec(&volumes)?,
    )
}

fn format_disk(device: &Disk) -> Result<Volume> {
    let hold = wipe::erase(device, false, &[])?;
    command::run(
        "parted",
        &[
            "--script",
            &device.path,
            "mklabel",
            "gpt",
            "mkpart",
            "AnimaData",
            "btrfs",
            "1MiB",
            "100%",
        ],
    )?;
    command::run("udevadm", &["settle"])?;
    let parts = disks::partitions(device, 1)?;
    hold.verify()?;
    command::run("wipefs", &["--all", &parts[0]])?;
    command::run("mkfs.btrfs", &["-f", &parts[0]])?;
    hold.verify()?;
    let identifier = command::capture("blkid", &["-s", "UUID", "-o", "value", &parts[0]])?;
    let identifier = std::str::from_utf8(&identifier)
        .map_err(|_| Error::Refused("The data filesystem identity is invalid."))?;
    let uuid = Uuid::parse_str(identifier.trim())
        .map_err(|_| Error::Refused("The data filesystem UUID is invalid."))?;
    Ok(Volume {
        uuid,
        model: device.model.clone(),
        serial: device.serial.clone(),
    })
}

fn volume_uuid(part: &str) -> Result<Uuid> {
    let identifier = command::capture("blkid", &["-s", "UUID", "-o", "value", part])?;
    let identifier = std::str::from_utf8(&identifier)
        .map_err(|_| Error::Refused("The data filesystem identity is invalid."))?;
    Uuid::parse_str(identifier.trim())
        .map_err(|_| Error::Refused("The data filesystem identity is invalid."))
}
