//! Volumes that an application or a person made inside a folder.
//!
//! Btrfs lets each account make them, and refuses to delete a volume that holds another. Their
//! names and the links around them are hostile text, so they are reached only through open
//! directories and get a name of ours before any program sees a path to them.
use crate::{
    Error, Result,
    volumes::{Place, Volumes},
};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, Stat, open, openat, renameat, statat};
use std::{
    ffi::CString,
    fs, io,
    os::fd::{AsFd as _, OwnedFd},
    path::Path,
};
use uuid::Uuid;

/// Where the volumes wait for their delete, beside the files of the folder.
pub const NESTED: &str = "nested";
/// Open directories at one time. A deeper one moves to the top of its volume first.
const DEPTH: usize = 64;
/// A snapshot has this inode number, always empty and not movable, where the original had a volume.
const LEFT_OUT: u64 = 2;
/// Someone who keeps making volumes cannot keep the broker here.
const ROUNDS: usize = 8;
const LAYERS: usize = 1000;
const IN_USE: &str = "An application still makes volumes in the folder. Stop it first.";

const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Move each volume inside `volume` to `apart`, which only root can enter, and delete it there.
/// Nothing is deleted before all volumes directly inside `volume` are out.
pub fn take_apart(volumes: &impl Volumes, volume: &Path, apart: &Path) -> Result<()> {
    let mut rounds = 0;
    while volume.try_exists()? && volumes.nested(volume)? {
        if rounds == ROUNDS {
            return Err(Error::InUse(IN_USE));
        }
        rounds += 1;
        make_apart(volumes, apart)?;
        move_out(volumes, volume, apart)?;
    }
    delete_all(volumes, apart)
}

/// Delete the volumes in one directory of a folder, or the directory when it is a volume itself.
/// True when it was one.
pub fn take_out(volumes: &impl Volumes, tree: Place<'_>, apart: &Path) -> Result<bool> {
    make_apart(volumes, apart)?;
    let place = open(apart, DIRECTORY, Mode::empty()).map_err(io::Error::from)?;
    let stat = statat(tree.directory, tree.name, AtFlags::SYMLINK_NOFOLLOW);
    let whole = volumes.is_volume(&stat.map_err(io::Error::from)?);
    if whole {
        take_volume(volumes, tree, &place)?;
    } else {
        let top = open_in(tree)?;
        while pass(volumes, &top, &place)? {}
    }
    delete_all(volumes, apart)?;
    fs::remove_dir(apart)?;
    Ok(whole)
}

fn make_apart(volumes: &impl Volumes, apart: &Path) -> Result<()> {
    if !apart.try_exists()? {
        fs::create_dir(apart)?;
        volumes.enclose(apart, false)?;
    }
    Ok(())
}

fn delete_all(volumes: &impl Volumes, apart: &Path) -> Result<()> {
    for _ in 0..LAYERS {
        if !delete_layer(volumes, apart)? {
            return Ok(());
        }
    }
    Err(Error::InUse(IN_USE))
}

/// Delete the volumes in `apart`. Those inside them come out for the next layer. False when there
/// was none.
fn delete_layer(volumes: &impl Volumes, apart: &Path) -> Result<bool> {
    if !apart.try_exists()? {
        return Ok(false);
    }
    let layer = fs::read_dir(apart)?.collect::<io::Result<Vec<_>>>()?;
    for volume in &layer {
        if volumes.nested(&volume.path())? {
            move_out(volumes, &volume.path(), apart)?;
        }
        volumes.delete(&volume.path())?;
    }
    Ok(!layer.is_empty())
}

fn move_out(volumes: &impl Volumes, volume: &Path, apart: &Path) -> Result<()> {
    let open = |path| open(path, DIRECTORY, Mode::empty()).map_err(io::Error::from);
    let (top, apart) = (open(volume)?, open(apart)?);
    volumes.unlock(top.as_fd())?;
    while pass(volumes, &top, &apart)? {}
    Ok(())
}

/// Walk one volume. True when a deep directory moved to its top, which needs another walk.
fn pass(volumes: &impl Volumes, top: &OwnedFd, apart: &OwnedFd) -> Result<bool> {
    let device = rustix::fs::fstat(top).map_err(io::Error::from)?.st_dev;
    let mut moved = false;
    let mut walk = vec![Dir::read_from(top).map_err(io::Error::from)?];
    loop {
        let depth = walk.len();
        let Some(directory) = walk.last_mut() else {
            return Ok(moved);
        };
        let Some((name, stat)) = next_directory(directory)? else {
            walk.pop();
            continue;
        };
        let directory = directory.fd().map_err(io::Error::from)?;
        let here = Place {
            directory,
            name: &name,
        };
        if volumes.is_volume(&stat) {
            take_volume(volumes, here, apart)?;
        } else if stat.st_dev == device && depth < DEPTH {
            let child = Dir::read_from(open_in(here)?).map_err(io::Error::from)?;
            walk.push(child);
        } else if stat.st_dev == device {
            renameat(directory, &name, top, fresh_name()?).map_err(io::Error::from)?;
            moved = true;
        }
    }
}

fn take_volume(volumes: &impl Volumes, from: Place<'_>, apart: &OwnedFd) -> Result<()> {
    volumes.unlock(open_in(from)?.as_fd())?;
    let to = Place {
        directory: apart.as_fd(),
        name: &fresh_name()?,
    };
    volumes.move_volume(from, to)
}

fn open_in(place: Place<'_>) -> Result<OwnedFd> {
    let opened = openat(place.directory, place.name, DIRECTORY, Mode::empty());
    Ok(opened.map_err(io::Error::from)?)
}

/// The next directory inside `directory`, never through a link.
fn next_directory(directory: &mut Dir) -> Result<Option<(CString, Stat)>> {
    while let Some(entry) = directory.next() {
        let name = entry.map_err(io::Error::from)?.file_name().to_owned();
        if [c".", c".."].contains(&name.as_c_str()) {
            continue;
        }
        let here = directory.fd().map_err(io::Error::from)?;
        let stat = statat(here, &name, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from)?;
        let directory = FileType::from_raw_mode(stat.st_mode) == FileType::Directory;
        if directory && stat.st_ino != LEFT_OUT {
            return Ok(Some((name, stat)));
        }
    }
    Ok(None)
}

fn fresh_name() -> Result<CString> {
    let name = CString::new(Uuid::now_v7().to_string());
    name.map_err(|_| Error::Storage("new name"))
}
