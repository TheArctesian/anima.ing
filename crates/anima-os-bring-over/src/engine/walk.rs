//! One walk through a hostile folder. The check and the copy both use it, so that they see the
//! same files.
use std::{
    collections::BTreeSet,
    ffi::{CStr, CString},
    fs::File,
    os::fd::OwnedFd,
};

use rustix::{
    fs::{AtFlags, Dir, FileType, Stat, fstat, statat},
    io::Errno,
};
use serde::{Deserialize, Serialize};

use super::{file, folder};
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
    fn enter(&mut self, name: &CStr) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn leave(&mut self, was: &Stat) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn file(&mut self, found: Found<'_>) -> Result<()>;
    /// # Errors
    /// The walk ends.
    fn left(&mut self, path: &str, why: Left) -> Result<()>;
}

struct Level {
    entries: Dir,
    stat: Stat,
    /// The length of the path of this folder.
    length: usize,
}

/// The parts that a person left out, and those that the walk met.
pub struct Skips<'a> {
    all: BTreeSet<&'a str>,
    met: usize,
}

impl<'a> Skips<'a> {
    #[must_use]
    pub fn new(parts: &'a [SourcePath]) -> Self {
        Self {
            all: parts.iter().map(SourcePath::as_str).collect(),
            met: 0,
        }
    }

    fn meets(&mut self, path: &str) -> bool {
        let skipped = self.all.contains(path);
        self.met += usize::from(skipped);
        skipped
    }

    /// Each part was at the source. Else a person left out something that has another name now,
    /// and it would be copied against the wish of the person.
    #[must_use]
    pub fn all_met(&self) -> bool {
        self.met == self.all.len()
    }
}

/// Visit all that is inside `top`, whose own path is `path`.
///
/// # Errors
/// The source cannot be read, or the visitor ends the walk.
pub fn walk(
    top: OwnedFd,
    path: &SourcePath,
    skips: &mut Skips<'_>,
    visit: &mut impl Visit,
) -> Result<()> {
    let whole = path.is_whole();
    let mut path = path.as_str().to_owned();
    let mut levels = vec![level(top, path.len())?];
    while let Some(here) = levels.last_mut() {
        path.truncate(here.length);
        let Some(entry) = here.entries.next() else {
            let stat = here.stat;
            levels.pop();
            if !levels.is_empty() {
                visit.leave(&stat)?;
            }
            continue;
        };
        let name = entry.map_err(Error::at_source)?.file_name().to_owned();
        if [c".", c".."].contains(&name.as_c_str()) {
            continue;
        }
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(&name.to_string_lossy());
        if skips.meets(&path) {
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
        if let Some(below) = meet(here_of(&levels)?, &name, &path, visit)? {
            if deepest {
                visit.left(&path, Left::BadPath)?;
                continue;
            }
            visit.enter(&name)?;
            levels.push(level(below, path.len())?);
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
    for entry in Dir::read_from(top).map_err(Error::at_source)? {
        let entry = entry.map_err(Error::at_source)?;
        let name = entry.file_name().to_str().unwrap_or_default();
        if works(name) && !is_system(name) {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

fn here_of(levels: &[Level]) -> Result<&Dir> {
    levels
        .last()
        .map(|level| &level.entries)
        .ok_or(Error::SourceGone)
}

fn level(open: OwnedFd, length: usize) -> Result<Level> {
    let stat = fstat(&open).map_err(Error::at_source)?;
    let entries = Dir::new(open).map_err(Error::at_source)?;
    Ok(Level {
        entries,
        stat,
        length,
    })
}

/// Visit one name. A folder is returned open.
fn meet(here: &Dir, name: &CString, path: &str, visit: &mut impl Visit) -> Result<Option<OwnedFd>> {
    let here = here.fd().map_err(Error::at_source)?;
    let seen = match statat(here, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(seen) => seen,
        Err(errno) => return refused(errno, path, visit),
    };
    let opened = match FileType::from_raw_mode(seen.st_mode) {
        FileType::Directory => folder(here, name.as_c_str()),
        FileType::RegularFile => file(here, name),
        FileType::Symlink => return visit.left(path, Left::Link).map(|()| None),
        _ => return visit.left(path, Left::Special).map(|()| None),
    };
    let opened = match opened {
        Ok(opened) => opened,
        Err(errno) => return refused(errno, path, visit),
    };
    let stat = fstat(&opened).map_err(Error::at_source)?;
    match FileType::from_raw_mode(stat.st_mode) {
        FileType::Directory => Ok(Some(opened)),
        FileType::RegularFile => visit
            .file(Found {
                path,
                name,
                file: opened.into(),
                stat,
            })
            .map(|()| None),
        // Another file took the name after the first look.
        _ => Err(Error::SourceChanged),
    }
}

fn refused(errno: Errno, path: &str, visit: &mut impl Visit) -> Result<Option<OwnedFd>> {
    let why = match errno {
        // A server can list a name that nobody can open, such as a link that points out.
        Errno::ACCESS | Errno::PERM | Errno::NOENT => Left::NoAccess,
        Errno::XDEV => Left::OtherDrive,
        other => return Err(Error::at_source(other)),
    };
    visit.left(path, why).map(|()| None)
}
