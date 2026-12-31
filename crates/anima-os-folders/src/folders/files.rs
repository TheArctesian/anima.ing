//! The files inside one folder, for a person who looks through it.
//!
//! Applications and people write here, so each name and link is hostile. A path is resolved once,
//! by the kernel, from the open top of the folder; after that only open directories count.
mod listing;
pub(super) mod partial;
mod path;
#[cfg(test)]
mod tests;
pub(super) mod tree;

use super::Folders;
use crate::{
    Error, Result,
    budget::Budget,
    request::Kind,
    volumes::{Volumes, path_of},
};
use listing::Page;
use path::FilePath;
use rustix::{
    fs::{
        AtFlags, Mode, OFlags, RenameFlags, ResolveFlags, mkdirat, open, openat2, renameat_with,
        statat, unlinkat,
    },
    io::Errno,
};
use std::{
    ffi::CString,
    os::fd::{AsFd, OwnedFd},
};
use uuid::Uuid;

/// Names in one directory. More would keep the only thread of the broker too long.
const MOST_ENTRIES: usize = 200_000;

const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC);

const INSIDE: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_MAGICLINKS)
    .union(ResolveFlags::NO_XDEV);

/// What a person saw and typed before an erase.
#[derive(Clone, Copy)]
pub struct Shown<'a> {
    pub kind: Kind,
    pub name: &'a str,
}

/// A name in a directory that is open.
struct Entry {
    directory: OwnedFd,
    name: CString,
}

impl<V: Volumes> Folders<V> {
    /// One page of a directory. `after` is the `next` of the page before it.
    pub fn list_files(&self, id: Uuid, path: &str, after: Option<&str>) -> Result<Page> {
        let path = FilePath::parse(path)?;
        let directory = enter(self.open_files(id)?, path.text())?;
        listing::page(&directory, after, MOST_ENTRIES)
    }

    pub fn make_directory(&self, id: Uuid, path: &str) -> Result<()> {
        let new = self.entry(id, path)?;
        // The group can use it also when a stop falls before its access is set.
        mkdirat(&new.directory, &new.name, Mode::RWXU | Mode::RWXG).map_err(refused)?;
        let shared = enter(&new.directory, &new.name)
            .and_then(|made| self.volumes.share(&path_of(made.as_fd()), false));
        if shared.is_err() {
            unlinkat(&new.directory, &new.name, AtFlags::REMOVEDIR).map_err(refused)?;
        }
        shared
    }

    /// Move a file or a directory inside the folder. It never replaces another one.
    pub fn move_file(&self, id: Uuid, from: &str, to: &str) -> Result<()> {
        let (from, to) = (self.entry(id, from)?, self.entry(id, to)?);
        let moved = renameat_with(
            &from.directory,
            &from.name,
            &to.directory,
            &to.name,
            RenameFlags::NOREPLACE,
        );
        moved.map_err(|error| match error {
            Errno::INVAL => Error::BadPath("A directory cannot move into itself."),
            Errno::XDEV => Error::InUse(
                "An application made a separate volume here. Files cannot move into or out of it.",
            ),
            error => refused(error),
        })
    }

    /// Erase a file, a link or a whole directory for good. Restore points keep what they hold.
    /// A large directory can need more than one request; until the last one it keeps its name.
    pub fn remove_file(&self, id: Uuid, path: &str, shown: Shown<'_>) -> Result<()> {
        let old = self.entry(id, path)?;
        if old.name.as_bytes() != shown.name.as_bytes() {
            return Err(Error::NotConfirmed);
        }
        let now = statat(&old.directory, &old.name, AtFlags::SYMLINK_NOFOLLOW);
        if listing::kind_of(&now.map_err(refused)?) != shown.kind {
            return Err(Error::Changed);
        }
        let budget = Budget::new(self.erase_time);
        erase(&self.volumes, &old, shown.kind, budget)
    }

    fn entry(&self, id: Uuid, path: &str) -> Result<Entry> {
        let (parent, name) = FilePath::parse(path)?.split()?;
        Ok(Entry {
            directory: enter(self.open_files(id)?, parent.text())?,
            name,
        })
    }

    /// The top of a folder that is not in Removed. Only root can change the path to it.
    fn open_files(&self, id: Uuid) -> Result<OwnedFd> {
        self.record.active(id)?;
        self.require_files(id)?;
        let files = self.files(id);
        open(&files, DIRECTORY | OFlags::NOFOLLOW, Mode::empty()).map_err(refused)
    }
}

/// Someone can swap the entry at any moment, so each step here works on one kind only: the first
/// never erases a directory, and the second enters nothing else.
fn erase(volumes: &impl Volumes, old: &Entry, kind: Kind, budget: Budget) -> Result<()> {
    if kind != Kind::Folder {
        let erased = unlinkat(&old.directory, &old.name, AtFlags::empty());
        return erased.map_err(|error| match error {
            Errno::ISDIR => Error::Changed,
            error => refused(error),
        });
    }
    let tree = enter(&old.directory, &old.name).map_err(|error| match error {
        Error::NotAFolder => Error::Changed,
        error => error,
    })?;
    tree::empty(volumes, &tree, budget)?;
    unlinkat(&old.directory, &old.name, AtFlags::REMOVEDIR).map_err(refused)
}

/// Open a directory below an open one: through no link, and not on another drive.
pub(super) fn enter(from: impl AsFd, path: impl rustix::path::Arg) -> Result<OwnedFd> {
    openat2(from, path, DIRECTORY, Mode::empty(), INSIDE).map_err(refused)
}

fn refused(error: Errno) -> Error {
    match error {
        Errno::NOENT => Error::NoEntry,
        Errno::EXIST => Error::EntryTaken,
        Errno::NOTDIR => Error::NotAFolder,
        Errno::LOOP | Errno::XDEV => Error::BadPath("The path goes through a link or a mount."),
        Errno::NAMETOOLONG => Error::BadPath("The path is too long."),
        Errno::NOSPC | Errno::DQUOT => Error::NoSpace("The folder or the drive is full."),
        Errno::NOTEMPTY => {
            Error::InUse("An application still writes in the directory. Stop it first.")
        }
        error => Error::Io(error.into()),
    }
}
