//! One page of the names in a directory.
#[cfg(test)]
mod tests;

use super::{path::SYSTEM, refused};
use crate::{Error, Result, request::Kind};
use rustix::{
    fs::{AtFlags, Dir, DirEntry, FileType, Stat, statat},
    io::Errno,
};
use serde::Serialize;
use std::{collections::BinaryHeap, os::fd::OwnedFd};

const PAGE: usize = 200;
/// The last second that a date of JavaScript can hold.
const LAST_TIME: u64 = 8_640_000_000_000;

#[derive(Debug, Serialize)]
pub struct Page {
    entries: Vec<Listed>,
    /// What to give back for the next page.
    next: Option<String>,
    /// The names in the whole directory that are not text.
    unreadable: usize,
    /// The names of the system in the whole directory.
    hidden: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    name: String,
    kind: Kind,
    bytes: Option<u64>,
    changed_at: Option<u64>,
}

/// The place of an entry in the order: folders first, then by name.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Position {
    after_folders: bool,
    name: String,
}

impl Position {
    fn parse(text: &str) -> Result<Self> {
        let (after_folders, name) = match text.split_once('/') {
            Some(("folder", name)) => (false, name),
            Some(("file", name)) => (true, name),
            _ => return Err(Error::BadRequest("Give back the \"next\" of a listing.")),
        };
        Ok(Self {
            after_folders,
            name: name.into(),
        })
    }

    fn text(&self) -> String {
        let group = if self.after_folders { "file" } else { "folder" };
        format!("{group}/{}", self.name)
    }
}

/// Read each name, and keep only those of the page. A directory of more than `most` names is
/// refused, because a part of it would be in no order.
pub fn page(directory: &OwnedFd, after: Option<&str>, most: usize) -> Result<Page> {
    let after = after.map(Position::parse).transpose()?;
    let mut kept = BinaryHeap::new();
    let (mut seen, mut unreadable, mut hidden) = (0, 0, 0);
    for entry in Dir::read_from(directory).map_err(refused)? {
        let entry = entry.map_err(refused)?;
        seen += 1;
        if seen > most {
            return Err(Error::TooMany(
                "The directory holds too many names to list.",
            ));
        }
        let Ok(name) = entry.file_name().to_str() else {
            unreadable += 1;
            continue;
        };
        if name.starts_with(SYSTEM) {
            hidden += 1;
            continue;
        }
        if [".", ".."].contains(&name) {
            continue;
        }
        let position = Position {
            after_folders: !is_folder(directory, &entry)?,
            name: name.into(),
        };
        if after.as_ref().is_none_or(|after| position > *after) {
            kept.push(position);
        }
        if kept.len() > PAGE + 1 {
            kept.pop();
        }
    }
    let mut kept = kept.into_sorted_vec();
    let more = kept.len() > PAGE;
    kept.truncate(PAGE);
    let next = kept.last().filter(|_| more).map(Position::text);
    let mut entries = Vec::with_capacity(kept.len());
    for position in kept {
        entries.extend(look(directory, position.name)?);
    }
    Ok(Page {
        entries,
        next,
        unreadable,
        hidden,
    })
}

fn is_folder(directory: &OwnedFd, entry: &DirEntry) -> Result<bool> {
    if entry.file_type() != FileType::Unknown {
        return Ok(entry.file_type() == FileType::Directory);
    }
    let stat = stat(directory, entry.file_name())?;
    Ok(stat.is_some_and(|stat| kind_of(&stat) == Kind::Folder))
}

/// Nothing when the entry went away since its name was read.
fn look(directory: &OwnedFd, name: String) -> Result<Option<Listed>> {
    let Some(stat) = stat(directory, name.as_str())? else {
        return Ok(None);
    };
    let kind = kind_of(&stat);
    let bytes = (kind == Kind::File).then_some(stat.st_size);
    Ok(Some(Listed {
        name,
        kind,
        bytes: bytes.and_then(|bytes| u64::try_from(bytes).ok()),
        changed_at: shown_time(stat.st_mtime),
    }))
}

fn stat(directory: &OwnedFd, name: impl rustix::path::Arg) -> Result<Option<Stat>> {
    match statat(directory, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => Ok(Some(stat)),
        Err(Errno::NOENT) => Ok(None),
        Err(error) => Err(refused(error)),
    }
}

/// An application can set any time.
fn shown_time(changed: i64) -> Option<u64> {
    let changed = u64::try_from(changed).ok();
    changed.filter(|changed| *changed <= LAST_TIME)
}

pub fn kind_of(stat: &Stat) -> Kind {
    match FileType::from_raw_mode(stat.st_mode) {
        FileType::Directory => Kind::Folder,
        FileType::RegularFile => Kind::File,
        _ => Kind::Other,
    }
}
