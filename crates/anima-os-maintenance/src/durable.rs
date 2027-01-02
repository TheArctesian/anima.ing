//! Replace a file so that a reader sees the old contents or the new contents, never part of a
//! write, also after a power loss (OS3-R20).
#[cfg(test)]
mod tests;

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write as _},
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
};

/// The extension of the temporary file beside each target. Readers that list a folder skip it.
pub const TEMPORARY_EXTENSION: &str = "pending";

/// Whether the kernel takes no more writes to the filesystem that is mounted at `mount`. Btrfs comes
/// to this by itself when it loses too many drives at once, and only a restart ends it.
///
/// It asks for the state of the filesystem and not of the mount, which a unit can have read-only.
///
/// # Errors
/// The mounts cannot be read.
pub fn refuses_writes(mount: &Path) -> io::Result<bool> {
    let mounts = fs::read_to_string("/proc/self/mountinfo")?;
    Ok(mount
        .to_str()
        .is_some_and(|mount| read_only(&mounts, mount)))
}

/// The last mount at a path hides the ones before it.
fn read_only(mounts: &str, mount: &str) -> bool {
    let options = mounts.lines().rev().find_map(|line| {
        let (own, filesystem) = line.split_once(" - ")?;
        (own.split(' ').nth(4)? == mount).then(|| filesystem.rsplit(' ').next())?
    });
    options.is_some_and(|options| options.split(',').any(|option| option == "ro"))
}

/// Replace `path` with `bytes`, durably.
///
/// The temporary file is `path` with the extension `pending`, made new with `O_EXCL` and
/// `O_NOFOLLOW`, so a FIFO, a symbolic link or a folder in its place is refused and never
/// opened. A regular file in its place is the remainder of an interrupted replace and is removed
/// first. The file is synced before the rename, and the parent folder after it. `mode` is the
/// mode of the new file; the process umask can only remove bits from it, as with `open(2)`.
///
/// Only one writer may replace a given target at a time: the caller holds its lock.
///
/// # Errors
/// The target name ends in `.pending`, the temporary path holds something other than a regular
/// file, or a step of the replace fails. The target is then unchanged.
pub fn replace(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    replace_with(path, mode, |file| file.write_all(bytes))
}

fn replace_with(
    path: &Path,
    mode: u32,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let temporary = temporary(path)?;
    let mut file = create(&temporary, mode)?;
    let written = write(&mut file)
        .and_then(|()| file.sync_all())
        .and_then(|()| still_named(&file, &temporary));
    if let Err(error) = written {
        // The write error is the one the caller needs. A temporary file that cannot be removed
        // now is a stale regular file, and the next replace removes it.
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    fs::rename(&temporary, path)?;
    File::open(parent(path))?.sync_all()
}

fn temporary(path: &Path) -> io::Result<PathBuf> {
    if path.file_name().is_none()
        || path
            .extension()
            .is_some_and(|extension| extension == TEMPORARY_EXTENSION)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The file to replace has no name that a temporary file can sit beside.",
        ));
    }
    Ok(path.with_extension(TEMPORARY_EXTENSION))
}

fn create(temporary: &Path, mode: u32) -> io::Result<File> {
    match create_new(temporary, mode) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(temporary)?.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "The temporary path holds something other than a regular file.",
                ));
            }
            fs::remove_file(temporary)?;
            create_new(temporary, mode)
        }
        other => other,
    }
}

fn create_new(temporary: &Path, mode: u32) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(temporary)
}

/// Refuse the rename when a different file took the temporary name during the write.
fn still_named(file: &File, temporary: &Path) -> io::Result<()> {
    let held = file.metadata()?;
    let named = fs::symlink_metadata(temporary)?;
    if (held.dev(), held.ino()) == (named.dev(), named.ino()) {
        Ok(())
    } else {
        Err(io::Error::other(
            "A different file took the temporary name during the write.",
        ))
    }
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
