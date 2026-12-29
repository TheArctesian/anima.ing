//! Replace a file so that a reader sees the old contents or the new contents, never a part.
//!
//! `anima_os_maintenance::durable` does the same for durable files on Linux only. Progress must
//! not wait for the disk, and the tests of the owners run on a Mac too, so this crate has its own.
use rustix::fs::OFlags;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write as _},
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
};

pub(crate) const TEMPORARY_EXTENSION: &str = "pending";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Keep {
    /// The new contents survive a power loss when the call returns.
    AfterPowerLoss,
    UntilRestart,
}

/// Only one writer may replace a file at a time: the caller holds the lock of the file.
pub(crate) fn replace(path: &Path, bytes: &[u8], keep: Keep) -> io::Result<()> {
    replace_with(path, keep, |file| file.write_all(bytes))
}

fn replace_with(
    path: &Path,
    keep: Keep,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let temporary = path.with_extension(TEMPORARY_EXTENSION);
    let mut file = create(&temporary)?;
    let written = write(&mut file).and_then(|()| match keep {
        Keep::AfterPowerLoss => file.sync_all(),
        Keep::UntilRestart => Ok(()),
    });
    if let Err(error) = written.and_then(|()| fs::rename(&temporary, path)) {
        // The first error is the one the caller needs. The next replace removes a leftover.
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    match keep {
        Keep::AfterPowerLoss => sync_parent(path),
        Keep::UntilRestart => Ok(()),
    }
}

/// Remove a file so that it stays removed after a power loss.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    sync_parent(path)
}

fn sync_parent(path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    File::open(parent)?.sync_all()
}

fn create(temporary: &Path) -> io::Result<File> {
    let new = || {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(OFlags::NOFOLLOW.bits().cast_signed())
            .open(temporary)
    };
    match new() {
        Err(error)
            if error.kind() == io::ErrorKind::AlreadyExists
                && fs::symlink_metadata(temporary)?.is_file() =>
        {
            fs::remove_file(temporary)?;
            new()
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_leaves_the_old_contents_and_no_leftover() {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("job.json");
        fs::write(&path, "old").expect("old file");
        let failed = replace_with(&path, Keep::AfterPowerLoss, |file| {
            file.write_all(b"ne")?;
            Err(io::ErrorKind::StorageFull.into())
        });
        assert_eq!(
            failed.expect_err("full disk").kind(),
            io::ErrorKind::StorageFull
        );
        assert_eq!(fs::read_to_string(&path).expect("read"), "old");
        assert_eq!(fs::read_dir(folder.path()).expect("list").count(), 1);
    }

    #[test]
    fn the_leftover_of_a_killed_write_is_replaced() {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("job.json");
        fs::write(path.with_extension(TEMPORARY_EXTENSION), "ha").expect("leftover");
        replace(&path, b"whole", Keep::AfterPowerLoss).expect("replace");
        assert_eq!(fs::read_to_string(&path).expect("read"), "whole");
    }

    #[test]
    fn a_link_in_the_temporary_place_is_never_followed() {
        let folder = tempfile::tempdir().expect("folder");
        let victim = folder.path().join("victim");
        fs::write(&victim, "safe").expect("victim");
        let path = folder.path().join("job.json");
        std::os::unix::fs::symlink(&victim, path.with_extension(TEMPORARY_EXTENSION))
            .expect("link");
        assert!(replace(&path, b"new", Keep::UntilRestart).is_err());
        assert_eq!(fs::read_to_string(&victim).expect("read"), "safe");
    }
}
