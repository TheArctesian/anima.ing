//! Reading of a folder that another program writes, and that may try to mislead the reader.
use rustix::{
    fs::{CWD, Dir, FileType, Mode, OFlags, Stat, fstat, openat},
    io::Errno,
};
use std::{
    fs::File,
    io::{self, Read as _},
    os::fd::OwnedFd,
    path::Path,
    time::{Duration, Instant},
};

const LOCK_LIMIT: Duration = Duration::from_secs(5);
const LOCK_PAUSE: Duration = Duration::from_millis(10);

/// An open folder of one owner. All reads go through it, so a swapped folder has no effect.
pub(crate) struct Folder {
    fd: OwnedFd,
    uid: u32,
}

impl Folder {
    /// # Errors
    /// The folder is absent, is a link, or a user other than `uid` can write to it.
    pub(crate) fn open(path: &Path, uid: u32) -> io::Result<Self> {
        let flags = OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::CLOEXEC;
        let fd = openat(CWD, path, flags, Mode::empty())?;
        private(&fstat(&fd)?, uid)?;
        Ok(Self { fd, uid })
    }

    /// The names of at most `limit` files, and whether there are more.
    pub(crate) fn names(&self, limit: usize) -> io::Result<(Vec<String>, bool)> {
        let mut names = Vec::new();
        for entry in Dir::read_from(&self.fd)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy();
            if name == "." || name == ".." {
                continue;
            }
            if names.len() == limit {
                return Ok((names, true));
            }
            names.push(name.into_owned());
        }
        Ok((names, false))
    }

    /// # Errors
    /// The file is absent, is not a plain private file of the owner, or is larger than `limit`.
    pub(crate) fn read(&self, name: &str, limit: u64) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.file(name)?.take(limit + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        Ok(bytes)
    }

    /// Whether a worker holds the lock `name`. An absent lock is not held.
    pub(crate) fn held(&self, name: &str) -> io::Result<bool> {
        let file = match self.file(name) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            other => other?,
        };
        // A shared lock, so that two readers do not take each other for a worker.
        match file.try_lock_shared() {
            Ok(()) => Ok(false),
            Err(std::fs::TryLockError::WouldBlock) => Ok(true),
            Err(std::fs::TryLockError::Error(error)) => Err(error),
        }
    }

    fn file(&self, name: &str) -> io::Result<File> {
        // Without `NONBLOCK`, a pipe in the place of the file would stop the reader.
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let fd = openat(&self.fd, name, flags, Mode::empty())?;
        let stat = fstat(&fd)?;
        private(&stat, self.uid)?;
        if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_nlink != 1 {
            return Err(Errno::INVAL.into());
        }
        Ok(File::from(fd))
    }
}

fn private(stat: &Stat, uid: u32) -> io::Result<()> {
    let writable_by_others = Mode::from_raw_mode(stat.st_mode).intersects(Mode::WGRP | Mode::WOTH);
    if stat.st_uid != uid || writable_by_others {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

/// Take the lock `path` for one holder. `None` means that another holder keeps it.
///
/// A reader holds a shared lock for an instant to see whether work runs, so one failed try does
/// not prove that there is another holder.
pub(crate) fn lock(path: &Path) -> io::Result<Option<File>> {
    let file = lock_file(path)?;
    let start = Instant::now();
    while start.elapsed() < LOCK_LIMIT {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => std::thread::sleep(LOCK_PAUSE),
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
        }
    }
    Ok(None)
}

/// Take the lock `path`, however long another holder keeps it. The lock of a program that ends
/// is free.
pub(crate) fn wait_for_lock(path: &Path) -> io::Result<File> {
    let file = lock_file(path)?;
    file.lock()?;
    Ok(file)
}

fn lock_file(path: &Path) -> io::Result<File> {
    let flags = OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    Ok(openat(CWD, path, flags, Mode::RUSR | Mode::WUSR)?.into())
}
