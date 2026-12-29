//! The last reading of a timer, kept so that a page opens without waking a drive.
use std::{
    fs::{self, File, OpenOptions, Permissions},
    io,
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _},
    path::Path,
};

use anima_os_maintenance::durable;
use serde::{Serialize, de::DeserializeOwned};

use crate::{Error, Result, records};

const DIRECTORY: &str = "/persist/anima-drives";
const MAX_BYTES: u64 = 256 * 1024;

pub const HEALTH: &str = "health.json";
pub const USAGE: &str = "usage.json";

/// The saved reading, or `None` before the first one.
pub fn read<T: DeserializeOwned>(name: &str) -> Result<Option<T>> {
    let Some(bytes) = records::protected(&Path::new(DIRECTORY).join(name), MAX_BYTES)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| Error::Refused("The saved drive reading is damaged."))
}

pub fn write(name: &str, reading: &impl Serialize) -> Result<()> {
    let directory = Path::new(DIRECTORY);
    match fs::create_dir(directory) {
        Ok(()) => fs::set_permissions(directory, Permissions::from_mode(0o700))?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    let metadata = fs::symlink_metadata(directory)?;
    if !metadata.is_dir() || metadata.uid() != 0 || metadata.mode() & 0o077 != 0 {
        return Err(Error::Refused("The folder of drive readings is unsafe."));
    }
    let _writer = lock(directory)?;
    Ok(durable::replace(
        &directory.join(name),
        &serde_json::to_vec(reading)?,
        0o600,
    )?)
}

fn lock(directory: &Path) -> Result<File> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(directory.join("lock"))?;
    lock.try_lock()
        .map_err(|_| Error::Refused("Another drive reading is being saved."))?;
    Ok(lock)
}
