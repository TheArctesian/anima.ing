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
    let Some(name) = (match last {
        Component::Normal(name) => name.to_str(),
        _ => None,
    }) else {
        return Err(refused());
    };
    match open_in(&folder, name, limit) {
        Hostile::Open(file) => Ok(file),
        Hostile::Absent => Err(io::ErrorKind::NotFound.into()),
        Hostile::Refused => Err(refused()),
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
    let mut bytes = Vec::new();
    open_plain(path, bound)?
        .take(bound + 1)
        .read_to_end(&mut bytes)?;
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
