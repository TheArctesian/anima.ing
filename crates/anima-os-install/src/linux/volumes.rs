use super::{
    Error, Result, command,
    disks::{self, Disk},
    persist, progress, wipe,
};
use anima_os_storage::{RECORD_NAME, Volume};
use std::path::Path;
use uuid::Uuid;

pub fn prepare(selected: &[Disk], destination: &Path) -> Result<()> {
    let mut volumes = Vec::new();
    for device in selected {
        progress("Preparing selected data volume", 0.5);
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
        volumes.push(Volume {
            uuid,
            model: device.model.clone(),
            serial: device.serial.clone(),
        });
    }
    persist::private_write(
        &destination.join(RECORD_NAME),
        &serde_json::to_vec(&volumes)?,
    )
}
