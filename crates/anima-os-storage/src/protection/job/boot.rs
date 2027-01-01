//! The boot partitions: the marks that the start rule reads, and the boot files of the new drive.
mod copy;
pub use copy::copy;

use std::{fs, io, os::unix::fs::DirBuilderExt as _, path::Path};

use anima_os_disks::{command, disks::Disk};
use anima_os_maintenance::durable;
use uuid::Uuid;

use super::super::{entries, plan, refusal::Result};
use super::failure;

const MOUNT: &str = "/run/anima-os/drive-boot";
const ALONE: &str = "anima-alone";
const JOINING: &str = "anima-joining";

/// A boot partition at a folder of its own. It can be mounted at `/boot` too.
struct Mounted {
    open: bool,
}

impl Mounted {
    fn open(part: &str) -> crate::Result<Self> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(MOUNT)?;
        let options = "umask=0077,nosuid,nodev,noexec";
        command::run("mount", &["-t", "vfat", "-o", options, part, MOUNT])?;
        Ok(Self { open: true })
    }

    /// The unmount writes what is left, so its failure counts.
    fn close(mut self) -> crate::Result<()> {
        self.open = false;
        Ok(command::run("umount", &[MOUNT])?)
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        if self.open
            && let Err(error) = command::run("umount", &[MOUNT])
        {
            eprintln!("anima-os-storage: the boot partition stays mounted: {error}");
        }
    }
}

fn with<T>(disk: &Disk, work: impl FnOnce(&Path) -> io::Result<T>) -> Result<T> {
    let part = plan::boot_partition(disk).ok_or(failure::MARK)?;
    let mounted = Mounted::open(&part.path)?;
    let result = work(Path::new(MOUNT))?;
    mounted.close()?;
    Ok(result)
}

/// Say on the drive that holds the files which partition is going to join it.
pub fn mark(source: &Disk, joining: Uuid) -> Result<()> {
    let text = format!("{joining}\n");
    let kept = with(source, |folder| {
        durable::replace(&folder.join(JOINING), text.as_bytes(), 0o600)?;
        flush(folder)?;
        fs::read_to_string(folder.join(JOINING))
    })?;
    if kept == text {
        Ok(())
    } else {
        Err(failure::MARK.into())
    }
}

/// Whether the mark of this job is there, which must be true before the other drive is erased.
pub fn marked(source: &Disk, joining: Uuid) -> Result<bool> {
    with(source, |folder| {
        match fs::read_to_string(folder.join(JOINING)) {
            Ok(text) => Ok(text.trim() == joining.to_string()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    })
}

/// Before a second drive comes: a system that mounts by label must not be started any more.
pub fn remove_old_entries(source: &Disk) -> Result<()> {
    with(source, |folder| {
        entries::remove_old(folder)?;
        flush(folder)
    })
}

/// Both drives are equal now. The marks count on either drive, so they go from both. Without
/// `anima-joining`, a drive that is marked as alone would stop the next start, so it goes last.
pub fn clear(drives: &[&Disk]) -> Result<()> {
    for name in [ALONE, JOINING] {
        for drive in drives {
            with(drive, |folder| remove(folder, name))?;
        }
    }
    Ok(())
}

/// The job ended before the new drive was of use, so the start must not wait for it.
pub fn forget(source: &Disk) -> Result<()> {
    with(source, |folder| remove(folder, JOINING))
}

fn remove(folder: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(folder.join(name)) {
        Ok(()) => flush(folder),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn flush(folder: &Path) -> io::Result<()> {
    Ok(rustix::fs::syncfs(fs::File::open(folder)?)?)
}
