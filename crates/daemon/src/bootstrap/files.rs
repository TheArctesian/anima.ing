//! The file work of the bootstrap, as root: a bounded read that follows no link and opens no FIFO
//! at any level (the daemon's account writes its own folder, and the operator's release folder
//! may hold anything). The last step of that read, and each write, is the one of the second unit
//! (`update::files`): a file with a second name or of another owner than its folder is refused
//! (F3 of U11), and a write is on the disk before its name is.

use std::fs::File;
use std::io::{self, Read as _};
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Component, Path};

use rustix::fs::{Mode, OFlags};

use crate::update::files::{Hostile, open_in};
pub(crate) use crate::update::files::{
    commit, create_next, durable, fsync_folder, link_over, next_to, remove,
};

const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);

/// Opens `path` (absolute) one part at a time, following no link at any part, and gives the
/// regular file at its end, of at most `limit` bytes, with the checks of `update::files::open_in`
/// at the last part. `NotFound` when a part is not there; each other refusal is `InvalidData`.
pub fn open_plain(path: &Path, limit: u64) -> io::Result<File> {
    let (folder, name) = walk(path)?;
    opened(open_in(&folder, name, limit))
}

/// [`open_plain`] of a file that only the account that runs this program (root on a machine) can
/// change: the file and its folder are of that account, and no other account can write either
/// (U11 final pass, B6). `InvalidData` for each other file.
pub fn open_closed(path: &Path, limit: u64) -> io::Result<File> {
    use std::os::unix::fs::MetadataExt as _;
    let refused = || io::Error::from(io::ErrorKind::InvalidData);
    let (folder, name) = walk(path)?;
    let me = rustix::process::geteuid().as_raw();
    if rustix::fs::fstat(&folder).map_err(|_| refused())?.st_uid != me {
        return Err(refused());
    }
    // `open_in` refuses a folder that others can write and a file of another owner than it.
    let file = opened(open_in(&folder, name, limit))?;
    if file.metadata()?.mode() & 0o022 != 0 {
        return Err(refused());
    }
    Ok(file)
}

/// The folder of the last part of `path`, reached from `/` with no link followed, and that part.
fn walk(path: &Path) -> io::Result<(OwnedFd, &str)> {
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
    match last {
        Component::Normal(name) => name.to_str().map(|name| (folder, name)).ok_or_else(refused),
        _ => Err(refused()),
    }
}

fn opened(hostile: Hostile) -> io::Result<File> {
    match hostile {
        Hostile::Open(file) => Ok(file),
        Hostile::Absent => Err(io::ErrorKind::NotFound.into()),
        Hostile::Refused => Err(io::ErrorKind::InvalidData.into()),
    }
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
    read_whole(open_plain(path, bound)?, limit)
}

/// The bytes of [`open_closed`], at most `limit`.
pub fn read_closed(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let bound = u64::try_from(limit).unwrap_or(u64::MAX);
    read_whole(open_closed(path, bound)?, limit)
}

fn read_whole(file: File, limit: usize) -> io::Result<Vec<u8>> {
    let bound = u64::try_from(limit).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    file.take(bound + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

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

/// Whether `path` is a real folder of the account that runs this program that no other account can
/// read or write: the bootstrap's own folder, with its lock, its journal and the copy of the legacy
/// unit (S6 of the U28 review).
#[must_use]
#[expect(
    clippy::verbose_bit_mask,
    reason = "a mask of the permission bits reads as the mode"
)]
pub fn private_folder(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    closed_folder(path)
        && std::fs::symlink_metadata(path).is_ok_and(|found| found.mode() & 0o077 == 0)
}

/// Whether no account but root, or the account that runs this program, can change the folder
/// `path` or a folder above it: each is a real folder of one of them that no other account can
/// write, or one with the sticky bit, in which no other account can rename or remove an entry of
/// root (`/tmp`). The path is first made canonical, from the deepest part that is there, so a
/// link above it is followed to the folder that it names, which is then checked.
#[must_use]
pub fn closed_path(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let me = rustix::process::geteuid().as_raw();
    let Some(there) = path.ancestors().find(|part| part.exists()) else {
        return false;
    };
    let Ok(canonical) = there.canonicalize() else {
        return false;
    };
    canonical.ancestors().all(|part| {
        std::fs::symlink_metadata(part).is_ok_and(|found| {
            found.is_dir()
                && (found.uid() == 0 || found.uid() == me)
                && (found.mode() & 0o022 == 0 || found.mode() & 0o1000 != 0)
        })
    })
}

/// Makes the folder `path` with `mode` when it is not there; `true` when this made it. A folder
/// that is there must be a real folder, not a link.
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
