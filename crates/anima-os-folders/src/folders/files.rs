//! The files inside one folder, for a person who looks through it.
//!
//! Applications and people write here, so each name and link is hostile. A path is resolved once,
//! by the kernel, from the open top of the folder; after that only open directories count.
mod listing;
mod path;
mod tree;

use super::{Folders, nested};
use crate::{
    Error, Result,
    volumes::{Place, Volumes, path_of},
};
use listing::Page;
use path::FilePath;
use rustix::{
    fs::{
        AtFlags, Mode, OFlags, RenameFlags, ResolveFlags, mkdirat, open, openat2, renameat_with,
        unlinkat,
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
            .and_then(|made| self.volumes.share(&path_of(made.as_fd())));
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
    pub fn remove_file(&self, id: Uuid, path: &str, typed: &str) -> Result<()> {
        let old = self.entry(id, path)?;
        if old.name.as_bytes() != typed.as_bytes() {
            return Err(Error::NotConfirmed);
        }
        match unlinkat(&old.directory, &old.name, AtFlags::empty()) {
            Err(Errno::ISDIR) => self.erase_directory(id, &old),
            erased => erased.map_err(refused),
        }
    }

    fn erase_directory(&self, id: Uuid, old: &Entry) -> Result<()> {
        let apart = self.directory(id).join(nested::NESTED);
        // An erase that stopped can have left volumes there.
        if apart.try_exists()? || self.volumes.nested(&self.files(id))? {
            let place = Place {
                directory: old.directory.as_fd(),
                name: &old.name,
            };
            if nested::take_out(&self.volumes, place, &apart)? {
                return Ok(());
            }
        }
        tree::empty(&enter(&old.directory, &old.name)?)?;
        unlinkat(&old.directory, &old.name, AtFlags::REMOVEDIR).map_err(refused)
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
