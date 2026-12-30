//! Erasing what a directory holds.
//!
//! An application can have made Btrfs volumes in it. They are erased like directories, because a
//! search for them first could take the whole time of each request and never end.
use super::{enter, refused};
use crate::{
    Error, Result,
    budget::Budget,
    volumes::{Place, Volumes},
};
use rustix::{
    fs::{AtFlags, Dir, fstat, renameat, unlinkat},
    io::Errno,
};
use std::{
    ffi::CString,
    os::fd::{AsFd as _, BorrowedFd, OwnedFd},
};
use uuid::Uuid;

/// Open directories at one time. A deeper one moves up first.
const DEPTH: usize = 64;
/// Someone who keeps making directories cannot keep the broker here.
const PASSES: usize = 1000;

/// Erase all that is in `top`. A link is erased itself; nothing is reached through it.
pub fn empty(volumes: &impl Volumes, top: &OwnedFd, budget: Budget) -> Result<()> {
    unlock(volumes, top)?;
    for _ in 0..PASSES {
        if !pass(volumes, top, budget)? {
            return Ok(());
        }
    }
    Err(refused(Errno::NOTEMPTY))
}

struct Level {
    name: CString,
    directory: Dir,
    volume: bool,
}

/// Walk the tree once. True when a directory moved up, which needs another walk.
fn pass(volumes: &impl Volumes, top: &OwnedFd, budget: Budget) -> Result<bool> {
    let (mut moved, mut above) = (false, Vec::new());
    let mut here = level(CString::default(), top, false)?;
    loop {
        let Some(name) = next_directory(&mut here.directory, budget)? else {
            let Some(parent) = above.pop() else {
                return Ok(moved);
            };
            let done = std::mem::replace(&mut here, parent);
            let parent = here.directory.fd().map_err(refused)?;
            gone(unlinkat(parent, &done.name, AtFlags::REMOVEDIR))?;
            budget.check()?;
            continue;
        };
        let directory = here.directory.fd().map_err(refused)?;
        let child = match enter(directory, &name) {
            Err(Error::NoEntry) => continue,
            child => child?,
        };
        let volume = unlock(volumes, &child)?;
        let from = Place {
            directory,
            name: &name,
        };
        if volume && !above.is_empty() {
            let (directory, name) = (top.as_fd(), &fresh_name()?);
            volumes.move_volume(from, Place { directory, name })?;
        } else if above.len() + 1 >= DEPTH {
            move_up(from, up(top, &above)?)?;
        } else {
            let child = level(name, &child, volume)?;
            above.push(std::mem::replace(&mut here, child));
            continue;
        }
        moved = true;
        budget.check()?;
    }
}

/// Where a deep directory goes. It cannot leave its volume, and each volume is directly in `top`.
fn up<'a>(top: &'a OwnedFd, above: &'a [Level]) -> Result<BorrowedFd<'a>> {
    match above.get(1) {
        Some(level) if level.volume => level.directory.fd().map_err(refused),
        _ => Ok(top.as_fd()),
    }
}

/// An empty directory goes at once: what a snapshot has in place of a volume cannot move.
fn move_up(from: Place<'_>, to: BorrowedFd<'_>) -> Result<()> {
    gone(
        match unlinkat(from.directory, from.name, AtFlags::REMOVEDIR) {
            Err(Errno::NOTEMPTY) => renameat(from.directory, from.name, to, fresh_name()?),
            erased => erased,
        },
    )
}

fn level(name: CString, directory: &OwnedFd, volume: bool) -> Result<Level> {
    Ok(Level {
        name,
        directory: Dir::read_from(directory).map_err(refused)?,
        volume,
    })
}

/// Make a volume writable, because its owner can have made it read-only. False for a plain
/// directory.
fn unlock(volumes: &impl Volumes, directory: &OwnedFd) -> Result<bool> {
    let volume = volumes.is_volume(&fstat(directory).map_err(refused)?);
    if volume {
        volumes.unlock(directory.as_fd())?;
    }
    Ok(volume)
}

/// Erase entries up to the next directory. The kernel says what is one, at the moment of the
/// erase, and it never follows a link here.
fn next_directory(directory: &mut Dir, budget: Budget) -> Result<Option<CString>> {
    while let Some(entry) = directory.next() {
        let name = entry.map_err(refused)?.file_name().to_owned();
        if [c".", c".."].contains(&name.as_c_str()) {
            continue;
        }
        let here = directory.fd().map_err(refused)?;
        match unlinkat(here, &name, AtFlags::empty()) {
            Err(Errno::ISDIR) => return Ok(Some(name)),
            erased => gone(erased)?,
        }
        budget.check()?;
    }
    Ok(None)
}

/// What another program erased first is erased too.
fn gone(erased: rustix::io::Result<()>) -> Result<()> {
    match erased {
        Ok(()) | Err(Errno::NOENT) => Ok(()),
        Err(error) => Err(refused(error)),
    }
}

pub fn fresh_name() -> Result<CString> {
    let name = CString::new(Uuid::now_v7().to_string());
    name.map_err(|_| Error::Storage("new name"))
}
