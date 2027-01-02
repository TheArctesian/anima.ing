//! The last reading of a timer, kept so that a page opens without waking a drive.
use std::{
    fs::{self, File, OpenOptions, Permissions, TryLockError},
    io,
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _},
    path::Path,
    thread,
    time::{Duration, Instant},
};

use anima_os_maintenance::durable;
use serde::{Serialize, de::DeserializeOwned};

use crate::{Error, Result, records};

pub const DIRECTORY: &str = "/persist/anima-drives";
/// For what cannot be written to the system drive any more. A restart empties it.
const THIS_START: &str = "/run/anima-os";
const MAX_BYTES: u64 = 256 * 1024;
/// Another timer holds the lock only while it writes one small file.
const LOCK_LIMIT: Duration = Duration::from_secs(10);
const LOCK_PAUSE: Duration = Duration::from_millis(50);

pub const HEALTH: &str = "health.json";
pub const USAGE: &str = "usage.json";

/// The saved reading, or `None` before the first one.
pub fn read<T: DeserializeOwned>(name: &str) -> Result<Option<T>> {
    read_in(DIRECTORY, name)
}

/// What was kept instead of a file that could not be written.
pub fn kept_for_this_start<T: DeserializeOwned>(name: &str) -> Result<Option<T>> {
    read_in(THIS_START, name)
}

fn read_in<T: DeserializeOwned>(directory: &str, name: &str) -> Result<Option<T>> {
    let Some(bytes) = records::protected(&Path::new(directory).join(name), MAX_BYTES)? else {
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
    let _writer = lock(directory, LOCK_LIMIT)?;
    Ok(durable::replace(
        &directory.join(name),
        &serde_json::to_vec(reading)?,
        0o600,
    )?)
}

pub fn keep_for_this_start(name: &str, reading: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(reading)?;
    let path = Path::new(THIS_START).join(name);
    Ok(durable::replace(&path, &bytes, 0o600)?)
}

/// Wait for the other timer, so that a finished reading is not lost.
fn lock(directory: &Path, limit: Duration) -> Result<File> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(directory.join("lock"))?;
    let deadline = Instant::now() + limit;
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(lock),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => thread::sleep(LOCK_PAUSE),
            Err(TryLockError::WouldBlock) => {
                return Err(Error::Refused("Another drive reading is being saved."));
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_waits_for_the_other_timer_but_not_forever() {
        let directory = std::env::temp_dir().join(format!("anima-drives-{}", std::process::id()));
        fs::create_dir_all(&directory).expect("a folder");
        let other = lock(&directory, Duration::ZERO).expect("a free lock");
        assert!(lock(&directory, Duration::from_millis(100)).is_err());

        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            drop(other);
        });
        assert!(lock(&directory, LOCK_LIMIT).is_ok());
        writer.join().expect("the other timer");
        fs::remove_dir_all(&directory).expect("an empty folder");
    }
}
