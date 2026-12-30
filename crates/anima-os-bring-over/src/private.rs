//! Small files that only root can read.
use std::{fs, io, path::Path};

use anima_os_maintenance::durable;
use serde::{Serialize, de::DeserializeOwned};

use crate::{Error, Result};

pub fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    durable::replace(path, bytes, 0o600).map_err(Error::at_records)
}

pub fn write(path: &Path, record: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(record).map_err(Error::at_records)?;
    replace(path, &bytes)
}

/// `None` when the file does not exist. A damaged one is an error.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(Error::at_records),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::at_records(error)),
    }
}

/// Remove a file so that it stays removed after a power loss. It can be absent.
pub fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other.map_err(Error::at_records)?,
    }
    let above = path.parent().unwrap_or(Path::new("."));
    fs::File::open(above)
        .and_then(|above| above.sync_all())
        .map_err(Error::at_records)
}
