//! Find the boot partition on the other drive of the mirrored system.
use crate::{Error, Result, command};
use std::{
    fs, io,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

const LABELS: [&str; 2] = ["ANIMA_EFI", "ANIMA_EFI2"];

#[derive(Debug, PartialEq, Eq)]
pub enum Other {
    /// The system has one drive.
    None,
    /// The system has two drives, and the other one is not here.
    Missing,
    /// The folder of the other drive in `/sys`.
    Disk(PathBuf),
}

/// The folder of the system filesystem in `/sys`.
async fn filesystem() -> Result<PathBuf> {
    let uuid = command::run("findmnt", &["-n", "-o", "UUID", "--mountpoint", "/persist"]).await?;
    let uuid = uuid.lines().next().unwrap_or_default().trim();
    uuid::Uuid::parse_str(uuid)
        .map_err(|_| Error::Refused("The system filesystem has no valid identity."))?;
    Ok(Path::new("/sys/fs/btrfs").join(uuid))
}

/// How many drives the filesystem has, with those that are missing.
fn members(filesystem: &Path) -> Result<usize> {
    Ok(names(&filesystem.join("devinfo"))?.len())
}

/// Whether the system is on more than one drive, also while one of them is missing.
pub async fn mirrored() -> Result<bool> {
    Ok(members(&filesystem().await?)? > 1)
}

pub async fn other() -> Result<Other> {
    let filesystem = filesystem().await?;
    if members(&filesystem)? < 2 {
        return Ok(Other::None);
    }
    let boot = fs::metadata("/boot")?.dev();
    let boot = format!(
        "{}:{}",
        nix::sys::stat::major(boot),
        nix::sys::stat::minor(boot)
    );
    among(&filesystem, &Path::new("/sys/dev/block").join(boot))
}

/// The drive of the filesystem that does not hold the boot partition `boot`.
pub(super) fn among(filesystem: &Path, boot: &Path) -> Result<Other> {
    match members(filesystem)? {
        0 | 1 => return Ok(Other::None),
        2 => {}
        _ => return Err(Error::Refused("A drive is being replaced.")),
    }
    let own = disk(boot)?;
    let mut disks = Vec::new();
    for name in names(&filesystem.join("devices"))? {
        disks.push(disk(&filesystem.join("devices").join(name))?);
    }
    if !disks.contains(&own) {
        return Err(Error::Refused(
            "The boot partition is not on a drive of the system.",
        ));
    }
    disks.retain(|disk| *disk != own);
    Ok(disks.pop().map_or(Other::Missing, Other::Disk))
}

/// The folder in `/sys` of the disk that holds a partition.
fn disk(partition: &Path) -> Result<PathBuf> {
    let partition = fs::canonicalize(partition)?;
    if !partition.join("partition").is_file() {
        return Err(Error::Refused("A system drive has no partitions."));
    }
    partition
        .parent()
        .map(Path::to_path_buf)
        .ok_or(Error::Refused("A system drive has no partitions."))
}

pub async fn boot_partition(disk: &Path) -> Result<String> {
    let mut found = Vec::new();
    for name in names(disk)? {
        if !disk.join(&name).join("partition").is_file() {
            continue;
        }
        let device = format!("/dev/{name}");
        // A partition with no filesystem makes blkid fail; it is not the one.
        let tags = command::run("blkid", &["-c", "/dev/null", "-o", "export", &device])
            .await
            .unwrap_or_default();
        if is_boot(&tags) {
            found.push(device);
        }
    }
    match (found.pop(), found.pop()) {
        (Some(device), None) => Ok(device),
        _ => Err(Error::Refused(
            "The other drive does not have exactly one boot partition.",
        )),
    }
}

pub(super) fn is_boot(tags: &str) -> bool {
    let tag = |name: &str| {
        tags.lines()
            .filter_map(|line| line.split_once('='))
            .find_map(|(key, value)| (key == name).then_some(value))
    };
    tag("TYPE") == Some("vfat") && tag("LABEL").is_some_and(|label| LABELS.contains(&label))
}

fn names(folder: &Path) -> io::Result<Vec<String>> {
    fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}
