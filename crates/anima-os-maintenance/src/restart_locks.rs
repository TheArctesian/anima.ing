//! Restart locks: each running agent or job that must not be cut holds one, and a safe restart
//! waits until no lock is held (AOS-046). A lock is a file in one shared folder with an exclusive
//! `flock`; the kernel releases it when its holder exits, so a crashed holder never holds a
//! restart. The folder is writable by the daemon group, so each entry is untrusted input.
#[cfg(test)]
mod tests;

use crate::Error;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read as _, Write as _},
    os::unix::fs::OpenOptionsExt as _,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Made by the image (`d 1770 root anima-daemon`); absent on a system that is not Anima OS.
pub const DIRECTORY: &str = "/run/anima-restart-locks";
/// While this exists, a restart is being prepared and no new lock is given.
const CLOSED: &str = "closed";
const LOCK_EXTENSION: &str = "lock";
const PENDING_EXTENSION: &str = "pending";
/// More entries than this is refused: the restart is deferred, never forced.
const LIMIT: usize = 256;
const RECORD_LIMIT: u64 = 256;
const UNNAMED: &str = "unnamed work";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u32,
    job: String,
}

/// A held restart lock. Dropping it releases the lock.
#[derive(Debug)]
pub struct RestartLock {
    _file: File,
    path: PathBuf,
}

/// The name of work as it shows in "waiting on <job>": short, printable, no path or secret.
#[must_use]
pub fn valid_job(job: &str) -> bool {
    (1..=64).contains(&job.len())
        && job.trim() == job
        && job
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b" -_.:#/".contains(&byte))
}

impl RestartLock {
    /// Hold a restart lock for `job` in the folder of this system. `None` when the system has no
    /// lock folder, so the caller runs as before on a system that is not Anima OS.
    ///
    /// # Errors
    /// The job name is invalid, a restart is being prepared (queue the work), or storage failed.
    pub fn hold(job: &str) -> Result<Option<Self>, Error> {
        Self::hold_in(Path::new(DIRECTORY), job)
    }

    /// [`RestartLock::hold`] in a given folder.
    ///
    /// # Errors
    /// As [`RestartLock::hold`].
    pub fn hold_in(directory: &Path, job: &str) -> Result<Option<Self>, Error> {
        if !valid_job(job) {
            return Err(Error::Refused("The restart lock names its work invalidly."));
        }
        match fs::symlink_metadata(directory) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(Error::Refused("The restart lock folder is invalid.")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        }
        if closed(directory)? {
            return Err(restart_prepared());
        }
        let id = Uuid::now_v7();
        let pending = directory.join(format!(".{id}.{PENDING_EXTENSION}"));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o640)
            .custom_flags(nix::libc::O_NOFOLLOW)
            .open(&pending)?;
        // Lock before the name is final, so a reader never sees a final name that is unlocked.
        let written = file.lock().and_then(|()| {
            file.write_all(&serde_json::to_vec(&Record {
                schema: 1,
                job: job.to_owned(),
            })?)
        });
        let path = directory.join(format!("{id}.{LOCK_EXTENSION}"));
        if let Err(error) = written.and_then(|()| fs::rename(&pending, &path)) {
            let _ = fs::remove_file(&pending);
            return Err(error.into());
        }
        let lock = Self { _file: file, path };
        // The restart side closes first and reads second; the holder renames first and checks
        // second. One of the two always sees the other.
        if closed(directory)? {
            drop(lock);
            return Err(restart_prepared());
        }
        Ok(Some(lock))
    }
}

impl Drop for RestartLock {
    fn drop(&mut self) {
        // A name that stays is unlocked once this file closes, and the restart side removes it.
        let _ = fs::remove_file(&self.path);
    }
}

fn restart_prepared() -> Error {
    Error::Refused("This device is preparing a restart. Queue the work.")
}

fn closed(directory: &Path) -> Result<bool, Error> {
    Ok(fs::symlink_metadata(directory.join(CLOSED))
        .map(|_| true)
        .or_else(|error| match error.kind() {
            io::ErrorKind::NotFound => Ok(false),
            _ => Err(error),
        })?)
}

/// While held, no new restart lock is given. Dropping it gives locks again; a restart that was
/// sent keeps it with [`Closure::keep`], and the boot clears `/run`.
#[derive(Debug)]
pub struct Closure {
    marker: Option<PathBuf>,
}

impl Closure {
    /// Stop giving new restart locks in the folder of this system. Root only.
    ///
    /// # Errors
    /// The marker could not be made.
    pub fn close() -> Result<Self, Error> {
        Self::close_in(Path::new(DIRECTORY))
    }

    /// [`Closure::close`] in a given folder. A system with no folder needs no marker.
    ///
    /// # Errors
    /// The marker could not be made.
    pub fn close_in(directory: &Path) -> Result<Self, Error> {
        match fs::symlink_metadata(directory) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(Error::Refused("The restart lock folder is invalid.")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self { marker: None });
            }
            Err(error) => return Err(error.into()),
        }
        let marker = directory.join(CLOSED);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o644)
            .custom_flags(nix::libc::O_NOFOLLOW)
            .open(&marker)
        {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                // A marker from a restart that did not finish: a regular file is ours to reuse.
                if !fs::symlink_metadata(&marker)?.is_file() {
                    fs::remove_file(&marker)?;
                    return Self::close_in(directory);
                }
            }
            Err(error) => return Err(error.into()),
        }
        Ok(Self {
            marker: Some(marker),
        })
    }

    /// Keep the marker after this value goes: the restart was sent.
    pub fn keep(mut self) {
        self.marker = None;
    }
}

impl Drop for Closure {
    fn drop(&mut self) {
        if let Some(marker) = self.marker.take()
            && let Err(error) = fs::remove_file(marker)
        {
            eprintln!("anima-os-maintenance: restart locks remain closed: {error}");
        }
    }
}

/// The work of each held restart lock in the folder of this system, sorted, without repeats.
///
/// # Errors
/// The folder holds more entries than the limit, or it could not be read.
pub fn held() -> Result<Vec<String>, Error> {
    held_in(Path::new(DIRECTORY))
}

/// [`held`] in a given folder. Entries whose lock is free are stale and are removed.
///
/// # Errors
/// As [`held`].
pub fn held_in(directory: &Path) -> Result<Vec<String>, Error> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut jobs = Vec::new();
    for (count, entry) in entries.enumerate() {
        if count >= LIMIT {
            return Err(Error::Refused(
                "Too many restart locks. The restart was deferred.",
            ));
        }
        let path = entry?.path();
        if !is_lock_name(&path) {
            continue;
        }
        if let Some(job) = held_job(&path)? {
            jobs.push(job);
        }
    }
    jobs.sort();
    jobs.dedup();
    Ok(jobs)
}

fn is_lock_name(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let identity = |stem: &str| Uuid::parse_str(stem).is_ok_and(|id| !id.is_nil());
    if let Some(stem) = name.strip_suffix(".lock") {
        return identity(stem);
    }
    name.strip_prefix('.')
        .and_then(|rest| rest.strip_suffix(".pending"))
        .is_some_and(identity)
}

/// The job of one entry when its lock is held; a free or foreign entry is removed.
fn held_job(path: &Path) -> Result<Option<String>, Error> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        // A link or a special file can hold no lock.
        Err(error) if error.raw_os_error() == Some(nix::libc::ELOOP) => {
            remove(path)?;
            return Ok(None);
        }
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        remove(path)?;
        return Ok(None);
    }
    match file.try_lock() {
        Ok(()) => {
            remove(path)?;
            Ok(None)
        }
        Err(fs::TryLockError::WouldBlock) => Ok(Some(job_of(file))),
        Err(fs::TryLockError::Error(error)) => Err(error.into()),
    }
}

fn remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// A held lock with a record that cannot be read still holds the restart.
fn job_of(file: File) -> String {
    let mut bytes = Vec::new();
    let read = file.take(RECORD_LIMIT + 1).read_to_end(&mut bytes);
    parse_job(read.ok().map(|_| bytes.as_slice())).unwrap_or_else(|| UNNAMED.to_owned())
}

fn parse_job(bytes: Option<&[u8]>) -> Option<String> {
    let bytes = bytes.filter(|bytes| bytes.len() as u64 <= RECORD_LIMIT)?;
    let record: Record = serde_json::from_slice(bytes).ok()?;
    (record.schema == 1 && valid_job(&record.job)).then_some(record.job)
}
