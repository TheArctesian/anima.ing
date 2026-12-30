//! Erasing what a directory holds.
use super::{enter, refused};
use crate::{Error, Result};
use rustix::{
    fs::{AtFlags, Dir, renameat, unlinkat},
    io::Errno,
};
use std::{ffi::CString, os::fd::OwnedFd};
use uuid::Uuid;

/// Open directories at one time. A deeper one moves to the top of the tree first.
const DEPTH: usize = 64;
/// Someone who keeps making directories cannot keep the broker here.
const PASSES: usize = 1000;

/// Erase all that is in `top`. A link is erased itself; nothing is reached through it.
pub fn empty(top: &OwnedFd) -> Result<()> {
    for _ in 0..PASSES {
        if !pass(top)? {
            return Ok(());
        }
    }
    Err(refused(Errno::NOTEMPTY))
}

struct Level {
    name: CString,
    directory: Dir,
}

/// Walk the tree once. True when a deep directory moved to its top, which needs another walk.
fn pass(top: &OwnedFd) -> Result<bool> {
    let read = |directory: &OwnedFd| Dir::read_from(directory).map_err(refused);
    let (mut moved, mut above) = (false, Vec::new());
    let mut here = Level {
        name: CString::default(),
        directory: read(top)?,
    };
    loop {
        let Some(name) = next_directory(&mut here.directory)? else {
            let Some(parent) = above.pop() else {
                return Ok(moved);
            };
            let done = std::mem::replace(&mut here, parent);
            let parent = here.directory.fd().map_err(refused)?;
            gone(unlinkat(parent, &done.name, AtFlags::REMOVEDIR))?;
            continue;
        };
        let directory = here.directory.fd().map_err(refused)?;
        if above.len() + 1 == DEPTH {
            let new = Uuid::now_v7().to_string();
            gone(renameat(directory, &name, top, new))?;
            moved = true;
            continue;
        }
        match enter(directory, &name) {
            Ok(child) => {
                let directory = read(&child)?;
                above.push(std::mem::replace(&mut here, Level { name, directory }));
            }
            Err(Error::NoEntry) => (),
            Err(error) => return Err(error),
        }
    }
}

/// Erase entries up to the next directory. The kernel says what is one, at the moment of the
/// erase, and it never follows a link here.
fn next_directory(directory: &mut Dir) -> Result<Option<CString>> {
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
