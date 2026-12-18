//! Serialize service handovers, joins, leaves and port changes in both applications.
use super::{
    Arc, AtomicBool, Channel, File, LinkError, Ordering, Path, PathBuf, fs, io, user_folders,
};
use std::fs::{OpenOptions, TryLockError};

/// The one join or leave that may run at a time.
#[derive(Debug, Default)]
pub struct Changing(Arc<AtomicBool>);

pub(in crate::link) struct Claim {
    active: Arc<AtomicBool>,
    _lock: std::fs::File,
}

impl Changing {
    pub(in crate::link) fn claim(&self) -> Result<Claim, LinkError> {
        let lock = change()?;
        if self.0.swap(true, Ordering::SeqCst) {
            return Err(LinkError::Busy);
        }
        Ok(Claim {
            active: Arc::clone(&self.0),
            _lock: lock,
        })
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.active.store(false, Ordering::SeqCst);
    }
}

pub(super) fn root() -> io::Result<PathBuf> {
    let path = user_folders::of_channel(Channel::Stable)
        .ok_or(io::ErrorKind::NotFound)?
        .join("link");
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt};
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&path)?;
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_dir()
            || meta.uid() != nix::unistd::getuid().as_raw()
            || meta.mode() & 0o022 != 0
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    #[cfg(windows)]
    {
        anima_windows::files::directory(&path)?;
        if !anima_windows::files::secure(&path, true)? {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    Ok(path)
}

pub(super) fn open(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

pub(super) fn acquire(path: &Path) -> io::Result<Option<File>> {
    let file = open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn change() -> Result<File, LinkError> {
    root()
        .and_then(|dir| acquire(&dir.join("change.lock")))
        .map_err(|_| LinkError::Folder)?
        .ok_or(LinkError::Busy)
}
