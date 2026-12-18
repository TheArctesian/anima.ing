//! The file work of the two units: a bounded read of a hostile file that follows no link and
//! opens no FIFO, a write that is on the disk before its name is (`fsync` of the file and of the
//! folder, measured in U3 at a loss of power), and one rename that puts a file at a name
//! (ROL-016).

use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};

/// What a hostile file is.
#[derive(Debug)]
pub enum Hostile {
    /// No file of that name, or no folder.
    Absent,
    /// A link, a FIFO, a folder, a file over the bound, a folder that others can write, a file
    /// with a second name (a hard link from outside the folder), or a file of another owner.
    Refused,
    Open(File),
}

const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Opens `name` in the daemon's folder `folder` (its folder of the request or of the check mark)
/// for a read of at most `limit` bytes, following no link at either level, and refusing each file
/// that is not regular, that has a second name, or that the owner of the folder does not own
/// (ROL-010). The daemon never makes a folder of root, so a folder of root at that place is not
/// the daemon's and is refused; a folder that is not there holds no file, as when systemd skipped
/// the bind of a folder that the daemon removed (U11 final pass, D3a).
pub fn open_hostile(folder: &Path, name: &str, limit: u64) -> Hostile {
    let dir = match open_folder(folder) {
        Ok(dir) => dir,
        Err(unread) => return unread.into(),
    };
    match rustix::fs::fstat(&dir) {
        Ok(stat) if stat.st_uid != 0 => open_in(&dir, name, limit),
        _ => Hostile::Refused,
    }
}

fn open_folder(folder: &Path) -> Result<OwnedFd, Unread> {
    match rustix::fs::open(folder, READ | OFlags::DIRECTORY, Mode::empty()) {
        Ok(dir) => Ok(dir),
        Err(rustix::io::Errno::NOENT) => Err(Unread::Absent),
        Err(_) => Err(Unread::Refused),
    }
}

/// [`open_hostile`] of `name` in a folder that is already open, with an owner of any account, for
/// a caller that reached the folder by its own walk (the bootstrap, U28) or for the unit's own
/// folder.
pub fn open_in(dir: &OwnedFd, name: &str, limit: u64) -> Hostile {
    let owner = match rustix::fs::fstat(dir) {
        Ok(stat) if stat.st_mode & 0o022 == 0 => stat.st_uid,
        _ => return Hostile::Refused,
    };
    let fd = match rustix::fs::openat(dir, name, READ | OFlags::NONBLOCK, Mode::empty()) {
        Ok(fd) => fd,
        Err(rustix::io::Errno::NOENT) => return Hostile::Absent,
        Err(_) => return Hostile::Refused,
    };
    let Ok(stat) = rustix::fs::fstat(&fd) else {
        return Hostile::Refused;
    };
    let size = u64::try_from(stat.st_size).unwrap_or(u64::MAX);
    let regular = FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile;
    if !regular || size > limit || stat.st_nlink != 1 || stat.st_uid != owner {
        return Hostile::Refused;
    }
    Hostile::Open(File::from(fd))
}

/// Why a hostile file gave no bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    Absent,
    Refused,
}

impl From<Unread> for Hostile {
    fn from(unread: Unread) -> Self {
        match unread {
            Unread::Absent => Self::Absent,
            Unread::Refused => Self::Refused,
        }
    }
}

/// The bytes of a hostile file of the daemon's folder, of at most `limit` bytes.
pub fn read_hostile(folder: &Path, name: &str, limit: usize) -> Result<Vec<u8>, Unread> {
    let bound = u64::try_from(limit).unwrap_or(u64::MAX);
    read_bounded(open_hostile(folder, name, bound), limit)
}

fn read_bounded(opened: Hostile, limit: usize) -> Result<Vec<u8>, Unread> {
    let file = match opened {
        Hostile::Open(file) => file,
        Hostile::Absent => return Err(Unread::Absent),
        Hostile::Refused => return Err(Unread::Refused),
    };
    let bound = u64::try_from(limit).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    match file.take(bound + 1).read_to_end(&mut bytes) {
        Ok(_) if bytes.len() <= limit => Ok(bytes),
        _ => Err(Unread::Refused),
    }
}

/// A file of the unit's own folder (a folder of root), or of the daemon's folder read by the daemon
/// itself, in its JSON form; `None` when it is absent or does not read.
pub fn read_own<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    const LIMIT: usize = 64 * 1024;
    let (folder, name) = (path.parent()?, path.file_name()?.to_str()?);
    let dir = open_folder(folder).ok()?;
    let bound = u64::try_from(LIMIT).unwrap_or(u64::MAX);
    let bytes = read_bounded(open_in(&dir, name, bound), LIMIT).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// `path` with `suffix` after its file name: the names of the temporary files of a write.
pub fn next_to(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A new file for a write, next to `path`, with `mode`; an old one of that name goes first.
pub fn create_next(path: &Path, mode: u32) -> io::Result<(File, PathBuf)> {
    let temporary = next_to(path, ".next");
    remove(&temporary)?;
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let fd = rustix::fs::open(&temporary, flags, Mode::from_raw_mode(mode))?;
    let file = File::from(fd);
    file.set_permissions(std::fs::Permissions::from_mode(mode))?;
    Ok((file, temporary))
}

/// Puts `file`, written at `temporary`, at `path` after it is on the disk.
pub fn commit(file: &File, temporary: &Path, path: &Path) -> io::Result<()> {
    file.sync_all()?;
    std::fs::rename(temporary, path)?;
    fsync_folder(path)
}

/// Writes `bytes` to `path` so that a loss of power leaves the old file or the new one.
pub fn durable(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let (mut file, temporary) = create_next(path, mode)?;
    file.write_all(bytes)?;
    commit(&file, &temporary, path)
}

/// Puts the file of `source` at `target` with one rename; `source` stays (ROL-016, ROL-017).
pub fn link_over(source: &Path, target: &Path) -> io::Result<()> {
    let temporary = next_to(target, ".link");
    remove(&temporary)?;
    std::fs::hard_link(source, &temporary)?;
    std::fs::rename(&temporary, target)?;
    fsync_folder(target)
}

/// Removes `path`; a file that is not there is no error.
pub fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// `fsync` of the folder of `path`, so a new name in it is on the disk.
pub fn fsync_folder(path: &Path) -> io::Result<()> {
    let folder = path.parent().unwrap_or(path);
    let fd = rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    rustix::fs::fsync(fd.as_fd())?;
    Ok(())
}

/// Whether two names are one file (a hard link), as the replacement checks it again after a stop.
pub fn same_file(first: &Path, second: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    match (std::fs::metadata(first), std::fs::metadata(second)) {
        (Ok(first), Ok(second)) => first.dev() == second.dev() && first.ino() == second.ino(),
        _ => false,
    }
}
