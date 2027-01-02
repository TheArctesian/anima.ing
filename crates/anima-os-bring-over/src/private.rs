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
    let record = bytes(path)?.map(|bytes| serde_json::from_slice(&bytes));
    record.transpose().map_err(Error::at_records)
}

/// `None` also when the file is damaged.
pub fn read_sound<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    Ok(bytes(path)?.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

fn bytes(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        other => other.map(Some).map_err(Error::at_records),
    }
}

/// Remove a file so that it stays removed after a power loss. It can be absent.
pub fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other.map_err(Error::at_records)?,
    }
    save_names(path)
}

/// An empty file that stays after a power loss.
pub fn mark(path: &Path) -> Result<()> {
    fs::File::create(path).map_err(Error::at_records)?;
    save_names(path)
}

/// Save which files the folder of `path` has.
fn save_names(path: &Path) -> Result<()> {
    let above = path.parent().unwrap_or(Path::new("."));
    fs::File::open(above)
        .and_then(|above| above.sync_all())
        .map_err(Error::at_records)
}
