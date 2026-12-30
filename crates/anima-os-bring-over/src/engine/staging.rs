//! The private folder inside a shared folder where a copy grows, and the step that makes it
//! visible.
//!
//! Applications may write in the shared folder, so the private one is known by its inode and not
//! by its name alone. Only root can look into it.
use std::{
    collections::BTreeSet,
    ffi::{CStr, CString},
    fs::File,
    io,
    os::fd::{AsFd as _, BorrowedFd, OwnedFd},
};

use rustix::{
    fs::{
        AtFlags, Dir, DirEntry, FileType, Gid, Mode, RenameFlags, Timestamps, Uid, fchmod, fchown,
        fstat, futimens, mkdirat, renameat_with, statat, syncfs, unlinkat,
    },
    io::Errno,
    process::geteuid,
};
use uuid::Uuid;

use super::{Access, folder};
use crate::{Error, Result, path::STAGING};

/// The file that is copied now. It gets its name after it was read back.
pub(super) const PART: &CStr = c"part";

pub struct Staging {
    above: OwnedFd,
    name: String,
    pub(super) open: OwnedFd,
}

impl Staging {
    /// Make the private folder of `job`, or open the one with the inode `known`.
    ///
    /// # Errors
    /// `NameTaken`: something else has its name.
    pub fn open(shared: OwnedFd, job: Uuid, known: Option<u64>) -> Result<Self> {
        let name = format!("{STAGING}{job}");
        if let Some(staging) =
            Self::find(shared.try_clone().map_err(Error::at_folder)?, job, known)?
        {
            return Ok(staging);
        }
        match mkdirat(&shared, &*name, Mode::RWXU) {
            Err(Errno::EXIST) => return Err(Error::NameTaken),
            other => other.map_err(Error::at_folder)?,
        }
        let open = folder(&shared, &*name).map_err(Error::at_folder)?;
        // The rule of the shared folder for new names gave more rights than those of root.
        fchmod(&open, Mode::RWXU).map_err(Error::at_folder)?;
        Ok(Self {
            above: shared,
            name,
            open,
        })
    }

    /// The private folder of `job`, when it is there. Without a known inode, one that only root
    /// can enter is ours: the program stopped before it could note the inode.
    ///
    /// # Errors
    /// The shared folder cannot be read.
    pub fn find(shared: OwnedFd, job: Uuid, known: Option<u64>) -> Result<Option<Self>> {
        let name = format!("{STAGING}{job}");
        let open = match folder(&shared, &*name) {
            Ok(open) => open,
            Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP | Errno::XDEV) => return Ok(None),
            Err(error) => return Err(Error::at_folder(error)),
        };
        let stat = fstat(&open).map_err(Error::at_folder)?;
        let closed = !Mode::from_raw_mode(stat.st_mode).intersects(Mode::RWXG | Mode::RWXO);
        let ours =
            stat.st_uid == geteuid().as_raw() && known.map_or(closed, |inode| inode == stat.st_ino);
        Ok(ours.then_some(Self {
            above: shared,
            name,
            open,
        }))
    }

    /// # Errors
    /// The folder cannot be read.
    pub fn inode(&self) -> Result<u64> {
        Ok(fstat(&self.open).map_err(Error::at_folder)?.st_ino)
    }

    /// Give each finished folder its name in the shared folder. A folder that is not here any more
    /// has its name since an earlier try. Nothing that exists is replaced.
    ///
    /// # Errors
    /// `NameTaken`: a name was taken during the copy. The other folders have their names then.
    pub fn place(&self, names: &[(usize, &str)]) -> Result<()> {
        // Every file is safe before it can be seen.
        syncfs(&self.open).map_err(Error::at_folder)?;
        let mut own = Vec::new();
        for (index, name) in names {
            let staged = staged_name(*index)?;
            match statat(&self.open, &staged, AtFlags::SYMLINK_NOFOLLOW) {
                Err(Errno::NOENT) => continue,
                other => other.map_err(Error::at_folder)?,
            };
            own.push((staged, (*name).to_owned()));
        }
        self.give_names(&self.open, own)
    }

    /// As `place`, for a whole drive: each name inside the one staged folder is a name in the
    /// shared folder.
    ///
    /// # Errors
    /// As `place`.
    pub fn place_whole(&self) -> Result<()> {
        syncfs(&self.open).map_err(Error::at_folder)?;
        let staged = folder(&self.open, staged_name(0)?.as_c_str()).map_err(Error::at_folder)?;
        let mut own = Vec::new();
        for entry in Dir::read_from(&staged).map_err(Error::at_folder)? {
            let name = entry.map_err(Error::at_folder)?.file_name().to_owned();
            if ![c".", c".."].contains(&name.as_c_str()) {
                let shown = name.to_str().map_err(|_| Error::Folder)?.to_owned();
                own.push((name, shown));
            }
        }
        self.give_names(&staged, own)
    }

    fn give_names(&self, from: &OwnedFd, own: Vec<(CString, String)>) -> Result<()> {
        let mut names = taken_names(self.above.as_fd())?;
        let mut taken = false;
        for (staged, name) in own {
            if !names.insert(name.to_lowercase()) {
                taken = true;
                continue;
            }
            match renameat_with(from, &staged, &self.above, &name, RenameFlags::NOREPLACE) {
                Err(Errno::EXIST) => taken = true,
                other => other.map_err(Error::at_folder)?,
            }
        }
        syncfs(&self.above).map_err(Error::at_folder)?;
        if taken { Err(Error::NameTaken) } else { Ok(()) }
    }

    /// Erase the private folder with all that is left in it.
    ///
    /// # Errors
    /// A part of it is still there.
    pub fn remove(self) -> Result<()> {
        empty(self.open.try_clone().map_err(Error::at_folder)?)?;
        // An application can have moved it and put another folder at its name.
        let here = statat(&self.above, &*self.name, AtFlags::SYMLINK_NOFOLLOW);
        if here.is_ok_and(|here| Some(here.st_ino) == self.inode().ok()) {
            unlinkat(&self.above, &*self.name, AtFlags::REMOVEDIR).map_err(Error::at_folder)?;
        }
        syncfs(&self.above).map_err(Error::at_folder)
    }
}

/// The folders have numbers here, so that their names cannot meet one of ours.
pub(super) fn staged_name(index: usize) -> Result<CString> {
    CString::new(index.to_string()).map_err(Error::at_folder)
}

/// The names in the shared folder in small letters. Windows and macOS see "Films" and "films" as
/// one.
///
/// # Errors
/// The shared folder cannot be read.
pub fn taken_names(shared: BorrowedFd<'_>) -> Result<BTreeSet<String>> {
    let entries = Dir::read_from(shared).map_err(Error::at_folder)?;
    let small = |entry: rustix::io::Result<DirEntry>| {
        let entry = entry.map_err(Error::at_folder)?;
        Ok(entry.file_name().to_string_lossy().to_lowercase())
    };
    entries.map(small).collect()
}

/// The depth is that of a copy, which has a limit.
fn empty(open: OwnedFd) -> Result<()> {
    let mut entries = Dir::new(open).map_err(Error::at_folder)?;
    while let Some(entry) = entries.next() {
        let name = entry.map_err(Error::at_folder)?.file_name().to_owned();
        if [c".", c".."].contains(&name.as_c_str()) {
            continue;
        }
        let here = entries.fd().map_err(Error::at_folder)?;
        let stat = statat(here, &name, AtFlags::SYMLINK_NOFOLLOW).map_err(Error::at_folder)?;
        let mut kind = AtFlags::empty();
        if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
            empty(folder(here, name.as_c_str()).map_err(Error::at_folder)?)?;
            kind = AtFlags::REMOVEDIR;
        }
        unlinkat(here, &name, kind).map_err(Error::at_folder)?;
    }
    Ok(())
}

impl Access {
    /// The owner first: a change of the owner takes the set-group-ID bit away.
    pub(super) fn give(self, open: impl std::os::fd::AsFd, mode: u32) -> io::Result<()> {
        let (user, group) = (Uid::from_raw(self.owner), Gid::from_raw(self.owner));
        fchown(&open, Some(user), Some(group))?;
        Ok(fchmod(&open, Mode::from_raw_mode(mode))?)
    }
}

/// Give a file or a folder the times that it has at the source.
pub(super) fn set_times(open: impl std::os::fd::AsFd, was: &rustix::fs::Stat) -> Result<()> {
    let time = rustix::fs::Timespec {
        tv_sec: was.st_mtime,
        tv_nsec: was.st_mtime_nsec.try_into().unwrap_or(0),
    };
    let times = Timestamps {
        last_access: time,
        last_modification: time,
    };
    futimens(open, &times).map_err(Error::at_folder)
}

pub(super) fn sync(file: &File) -> Result<()> {
    file.sync_all().map_err(Error::at_folder)
}
