//! One walk through a hostile folder. The check and the copy both use it, so that they see the
//! same files.
use std::{
    ffi::CStr,
    fs::File,
    os::fd::{AsFd as _, OwnedFd},
};

use rustix::{
    fs::{AtFlags, FileType, Stat, fstat, statat},
    io::Errno,
};
use serde::{Deserialize, Serialize};

use super::{again::Again, file, folder, names::Names, skips::Skips};
use crate::{
    Error, Result,
    path::{DEPTH, SourcePath, works},
};

const PATH_BYTES: usize = 4000;

/// Why something stays at the source only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Left {
    Link,
    /// A device, a pipe or a socket.
    Special,
    /// The name or the path cannot be kept.
    BadPath,
    NameTaken,
    /// The account may not read it, or the source lists it and does not give it.
    NoAccess,
    /// Another file system is mounted there.
    OtherDrive,
    /// The system of the old computer keeps it at the top of a drive for itself.
    System,
    /// The source answers, but not for this file or folder.
    Unreadable,
    /// It was another file each time that it was read.
    Changing,
    /// A chosen folder that was there at the check.
    NotFound,
}

pub struct Found<'a> {
    /// The path at the source, for the record only.
    pub path: &'a str,
    pub name: &'a CStr,
    pub file: File,
    pub stat: Stat,
}

pub trait Visit {
    /// The next names are inside this folder, until `leave`.
    ///
    /// # Errors
    /// The walk ends.
    fn enter(&mut self, path: &str, name: &CStr) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn leave(&mut self, was: &Stat) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn file(&mut self, found: Found<'_>, again: &mut Again<'_>) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn left(&mut self, path: &str, why: Left) -> Result<()>;
}

struct Level {
    open: OwnedFd,
    names: Names,
    stat: Stat,
    /// The length of the path of this folder.
    length: usize,
}

/// Visit all that is inside `top`, whose own path is `path`.
///
/// # Errors
/// The source went away, a part to leave out is gone, or the visitor ends the walk.
pub fn walk(
    top: OwnedFd,
    path: &SourcePath,
    (skips, again): (&mut Skips<'_>, &mut Again<'_>),
    visit: &mut impl Visit,
) -> Result<()> {
    let whole = path.is_whole();
    let mut path = path.as_str().to_owned();
    let Some(first) = level(Ok(top), &path, again)? else {
        return visit.left(&path, Left::Unreadable);
    };
    skips.require(&path, &first.open, &first.names)?;
    let mut levels = vec![first];
    while let Some(here) = levels.last_mut() {
        path.truncate(here.length);
        let Some(name) = here.names.following() else {
            let stat = here.stat;
            levels.pop();
            if !levels.is_empty() {
                visit.leave(&stat)?;
            }
            continue;
        };
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(&name.to_string_lossy());
        if skips.passes_by(&path) {
            continue;
        }
        let fits = path.len() <= PATH_BYTES && name.to_str().is_ok_and(works);
        if !fits {
            visit.left(&path, Left::BadPath)?;
            continue;
        }
        if whole && levels.len() == 1 && is_system(&path) {
            visit.left(&path, Left::System)?;
            continue;
        }
        let deepest = levels.len() == DEPTH;
        if let Some(below) = meet(&levels, (&name, &path), again, visit)? {
            if deepest {
                visit.left(&path, Left::BadPath)?;
                continue;
            }
            // Before anything inside it is copied.
            skips.require(&path, &below.open, &below.names)?;
            visit.enter(&path, &name)?;
            levels.push(below);
        }
    }
    Ok(())
}

/// What Windows, Linux and macOS keep at the top of each drive.
fn is_system(name: &str) -> bool {
    let name = name.to_lowercase();
    let known = ["system volume information", "$recycle.bin", "lost+found"];
    known.contains(&&*name) || name.starts_with(".trash")
}

/// The names at the top of a whole drive that the walk would bring.
///
/// # Errors
/// The source cannot be read.
pub fn top_names(top: &OwnedFd) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for name in Names::of(top).map_err(Error::at_source)?.each() {
        let name = name.to_str().unwrap_or_default();
        if works(name) && !is_system(name) {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// List a folder: twice as it is open, then through a new connection. `None`: the source answers,
/// but this folder cannot be read.
fn level(
    open: rustix::io::Result<OwnedFd>,
    path: &str,
    again: &mut Again<'_>,
) -> Result<Option<Level>> {
    if again.is_bad(path) {
        return Ok(None);
    }
    let length = path.len();
    let list = again.reading.folder;
    let read = |open: OwnedFd| -> rustix::io::Result<Level> {
        let names = list(open.as_fd()).or_else(|_| list(open.as_fd()))?;
        Ok(Level {
            stat: fstat(&open)?,
            names,
            open,
            length,
        })
    };
    if let Ok(level) = open.and_then(read) {
        again.worked();
        return level.names.require_few().map(|()| Some(level));
    }
    let Some(open) = again.reopen(path)? else {
        return Ok(None);
    };
    let level = match read(open) {
        Ok(level) => level,
        Err(errno) => return again.failed(path, errno).map(|()| None),
    };
    again.rescued()?;
    level.names.require_few().map(|()| Some(level))
}

/// Visit one name. A folder is returned open.
fn meet(
    levels: &[Level],
    (name, path): (&CStr, &str),
    again: &mut Again<'_>,
    visit: &mut impl Visit,
) -> Result<Option<Level>> {
    let here = &levels.last().ok_or(Error::SourceGone)?.open;
    let look = || statat(here, name, AtFlags::SYMLINK_NOFOLLOW);
    let kind = match look().or_else(|_| look()) {
        Ok(seen) => FileType::from_raw_mode(seen.st_mode),
        Err(errno) => match refused(errno) {
            Some(why) => return visit.left(path, why).map(|()| None),
            // Only a new connection can tell a bad name from a source that went away.
            None => FileType::Unknown,
        },
    };
    let opened = match kind {
        FileType::Symlink => return visit.left(path, Left::Link).map(|()| None),
        FileType::Directory => folder(here, name),
        FileType::RegularFile => file(here, name).or_else(|_| file(here, name)),
        FileType::Unknown => Err(Errno::IO),
        _ => return visit.left(path, Left::Special).map(|()| None),
    };
    if let Err(errno) = opened
        && let Some(why) = refused(errno)
    {
        return visit.left(path, why).map(|()| None);
    }
    if kind == FileType::Directory {
        let below = level(opened, path, again)?;
        if below.is_none() {
            visit.left(path, Left::Unreadable)?;
        }
        return Ok(below);
    }
    let opened = match opened {
        Ok(opened) => Some(opened),
        Err(_) if again.is_bad(path) => None,
        Err(_) => again.reopen(path)?,
    };
    let looked = opened.and_then(|open| Some((fstat(&open).ok()?, open)));
    let Some((stat, open)) = looked else {
        return visit.left(path, Left::Unreadable).map(|()| None);
    };
    match FileType::from_raw_mode(stat.st_mode) {
        FileType::RegularFile => {
            let file = open.into();
            let found = Found {
                path,
                name,
                file,
                stat,
            };
            visit.file(found, again).map(|()| None)
        }
        // Another thing took the name after the first look.
        _ => visit.left(path, Left::Changing).map(|()| None),
    }
}

/// The source answers for this one name, and it says no.
const fn refused(errno: Errno) -> Option<Left> {
    match errno {
        // A server can list a name that nobody can open, such as a link that points out.
        Errno::ACCESS | Errno::PERM | Errno::NOENT => Some(Left::NoAccess),
        Errno::XDEV => Some(Left::OtherDrive),
        Errno::LOOP | Errno::NOTDIR | Errno::ISDIR => Some(Left::Changing),
        _ => None,
    }
}
