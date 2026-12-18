//! The file work of the bootstrap, as root: a bounded read that follows no link and opens no FIFO
//! at any level (the daemon's account writes its own folder, and the operator's release folder
//! may hold anything), and a write that is on the disk before its name is, with one rename.

use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Component, Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};

const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);

/// Opens `path` (absolute) one part at a time, following no link at any part, and gives the
/// regular file at its end, of at most `limit` bytes. `NotFound` when a part is not there; each
/// other refusal is `InvalidData`.
pub fn open_plain(path: &Path, limit: u64) -> io::Result<File> {
    let refused = || io::Error::from(io::ErrorKind::InvalidData);
    let mut parts = path.components();
    if parts.next() != Some(Component::RootDir) {
        return Err(refused());
    }
    let mut folder: OwnedFd = rustix::fs::open("/", READ | OFlags::DIRECTORY, Mode::empty())?;
    let parts: Vec<Component<'_>> = parts.collect();
    let Some((last, folders)) = parts.split_last() else {
        return Err(refused());
    };
    for part in folders {
        let Component::Normal(name) = part else {
            return Err(refused());
        };
        folder = rustix::fs::openat(&folder, *name, READ | OFlags::DIRECTORY, Mode::empty())
            .map_err(errno)?;
    }
    let Component::Normal(name) = last else {
        return Err(refused());
    };
    let fd = rustix::fs::openat(&folder, *name, READ, Mode::empty()).map_err(errno)?;
    let stat = rustix::fs::fstat(&fd)?;
    let size = u64::try_from(stat.st_size).unwrap_or(u64::MAX);
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || size > limit {
        return Err(refused());
    }
    Ok(File::from(fd))
}

fn errno(error: rustix::io::Errno) -> io::Error {
    if error == rustix::io::Errno::NOENT {
        io::ErrorKind::NotFound.into()
    } else {
        io::ErrorKind::InvalidData.into()
    }
}

/// The bytes of [`open_plain`], at most `limit`.
pub fn read_plain(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let bound = u64::try_from(limit).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    open_plain(path, bound)?
        .take(bound + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

/// `path` with `suffix` after its file name.
pub fn next_to(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A new file next to `path` for a write, with `mode`; an old one of that name goes first.
pub fn create_next(path: &Path, mode: u32) -> io::Result<(File, PathBuf)> {
    let temporary = next_to(path, ".next");
    remove(&temporary)?;
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(
        &temporary,
        flags,
        Mode::from_raw_mode(mode),
    )?);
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

/// Gives the file at `source` the second name `target`, with one rename.
pub fn link_over(source: &Path, target: &Path) -> io::Result<()> {
    let temporary = next_to(target, ".link");
    remove(&temporary)?;
    std::fs::hard_link(source, &temporary)?;
    std::fs::rename(&temporary, target)?;
    fsync_folder(target)
}

/// Removes the file `path`; a file that is not there is no error.
pub fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// `fsync` of the folder of `path`, so that a new name in it is on the disk.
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

/// Makes the folder `path` with `mode` when it is not there; `true` when this made it. A folder
/// that is there must be a real folder, not a link.
/// Whether `path` is a real folder of the account that runs this program (root on a machine) that
/// no other account can write (F6 of U11): the folder of the programs that root runs.
#[must_use]
pub fn closed_folder(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::symlink_metadata(path).is_ok_and(|found| {
        found.is_dir()
            && found.uid() == rustix::process::geteuid().as_raw()
            && found.mode() & 0o022 == 0
    })
}

pub fn make_folder(path: &Path, mode: u32) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(found) if found.is_dir() => Ok(false),
        Ok(_) => Err(io::ErrorKind::InvalidData.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            std::fs::create_dir_all(path)?;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
            fsync_folder(path)?;
            Ok(true)
        }
        Err(error) => Err(error),
    }
}
