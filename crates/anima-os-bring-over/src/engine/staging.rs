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
        AtFlags, Dir, DirEntry, FileType, Gid, Mode, RenameFlags, Stat, Timespec, Timestamps, Uid,
        fchmod, fchown, fstat, futimens, mkdirat, renameat_with, statat, syncfs, unlinkat,
    },
    io::Errno,
    process::geteuid,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Access, Amount, folder, names::Names};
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

    /// Give what is finished its name in the shared folder. What is not here any more has its name
    /// since an earlier try. Nothing that exists is replaced.
    ///
    /// # Errors
    /// `NameTaken`: a name is taken. When that is known at the start, nothing gets a name.
    pub fn place(&self, spots: &[Spot]) -> Result<()> {
        // Every file is safe before it can be seen.
        syncfs(&self.open).map_err(Error::at_folder)?;
        let names = taken_names(self.above.as_fd())?;
        let mut waiting = Vec::new();
        for spot in spots {
            if self.holds(spot)? {
                if names.contains(&spot.name.to_lowercase()) {
                    return Err(Error::NameTaken);
                }
                waiting.push(spot);
            }
        }
        let placed = waiting.into_iter().try_for_each(|spot| {
            let (from, staged) = self.at(spot)?;
            match renameat_with(
                from,
                staged,
                &self.above,
                &spot.name,
                RenameFlags::NOREPLACE,
            ) {
                Err(Errno::EXIST) => Err(Error::NameTaken),
                other => other.map_err(Error::at_folder),
            }
        });
        syncfs(&self.above).map_err(Error::at_folder)?;
        placed
    }

    fn at(&self, spot: &Spot) -> Result<(OwnedFd, CString)> {
        let staged = CString::new(spot.staged.as_str()).map_err(Error::at_folder)?;
        let from = spot.inside.as_deref().unwrap_or(".");
        Ok((folder(&self.open, from).map_err(Error::at_folder)?, staged))
    }

    /// Whether this one has no name in the shared folder yet.
    ///
    /// # Errors
    /// The private folder cannot be read.
    pub fn holds(&self, spot: &Spot) -> Result<bool> {
        let (from, staged) = self.at(spot)?;
        match statat(from, staged, AtFlags::SYMLINK_NOFOLLOW) {
            Err(Errno::NOENT) => Ok(false),
            other => other.map(|_| true).map_err(Error::at_folder),
        }
    }

    /// Whether the private folder has a copy of a file at this path with the size and the time of
    /// `was`.
    pub(super) fn has_copy(&self, path: &str, was: &Stat) -> bool {
        let staged = statat(&self.open, path, AtFlags::SYMLINK_NOFOLLOW);
        staged.is_ok_and(|staged| is_copy(&staged, was))
    }

    /// The files in one staged place.
    ///
    /// # Errors
    /// The private folder cannot be read.
    pub fn amount(&self, spot: &Spot) -> Result<Amount> {
        let mut found = Amount::default();
        let (from, staged) = self.at(spot)?;
        let stat = statat(&from, &staged, AtFlags::SYMLINK_NOFOLLOW);
        let stat = stat.map_err(Error::at_folder)?;
        if !is_folder(&stat) {
            found.add(u64::try_from(stat.st_size).unwrap_or(0));
            return Ok(found);
        }
        let open = folder(from, staged).map_err(Error::at_folder)?;
        each(&open, "", &mut |_, stat, _| {
            if !is_folder(stat) {
                found.add(u64::try_from(stat.st_size).unwrap_or(0));
            }
            Ok(true)
        })?;
        Ok(found)
    }

    /// The names inside the staged folder of a whole drive.
    ///
    /// # Errors
    /// The private folder cannot be read.
    pub fn whole(&self) -> Result<Vec<Spot>> {
        let name = staged_name(0)?;
        let open = folder(&self.open, name.as_c_str()).map_err(Error::at_folder)?;
        let spot = |name: CString| {
            let name = name.into_string().map_err(|_| Error::Folder)?;
            Ok(Spot {
                inside: Some("0".into()),
                staged: name.clone(),
                name,
            })
        };
        let names = Names::of(open).map_err(Error::at_folder)?;
        names.each().map(spot).collect()
    }

    /// Erase each name in the folder `index` that is not `met`, and count the files that stay.
    /// `path` is the path of the folder at the source.
    pub(super) fn sweep(
        &self,
        index: usize,
        path: &str,
        met: &dyn Fn(&str) -> bool,
    ) -> Result<u64> {
        let name = staged_name(index)?;
        let open = folder(&self.open, name.as_c_str()).map_err(Error::at_folder)?;
        let mut files = 0;
        each(&open, path, &mut |here, stat, (name, path)| {
            if !met(path) {
                erase(here, name)?;
                return Ok(false);
            }
            files += u64::from(!is_folder(stat));
            Ok(true)
        })?;
        Ok(files)
    }

    /// Erase the private folder with all that is left in it.
    ///
    /// # Errors
    /// A part of it is still there.
    pub fn remove(self) -> Result<()> {
        empty(&self.open)?;
        // An application can have moved it and put another folder at its name.
        let here = statat(&self.above, &*self.name, AtFlags::SYMLINK_NOFOLLOW);
        if here.is_ok_and(|here| Some(here.st_ino) == self.inode().ok()) {
            unlinkat(&self.above, &*self.name, AtFlags::REMOVEDIR).map_err(Error::at_folder)?;
        }
        syncfs(&self.above).map_err(Error::at_folder)
    }
}

/// One finished file or folder, and the name that it gets.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spot {
    /// The staged folder that holds it, when it is not a chosen folder itself.
    pub inside: Option<String>,
    pub staged: String,
    pub name: String,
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

fn is_folder(stat: &Stat) -> bool {
    FileType::from_raw_mode(stat.st_mode) == FileType::Directory
}

/// Look at each name below `open`. `look` says whether to go into a folder. The depth is that of a
/// copy, which has a limit.
fn each(open: &OwnedFd, path: &str, look: &mut Look<'_>) -> Result<()> {
    for name in Names::of(open).map_err(Error::at_folder)?.each() {
        let stat = statat(open, &name, AtFlags::SYMLINK_NOFOLLOW).map_err(Error::at_folder)?;
        let above = if path.is_empty() { "" } else { "/" };
        let path = format!("{path}{above}{}", name.to_string_lossy());
        if look(open, &stat, (&name, &path))? && is_folder(&stat) {
            let below = folder(open, name.as_c_str()).map_err(Error::at_folder)?;
            each(&below, &path, look)?;
        }
    }
    Ok(())
}

type Look<'a> = dyn FnMut(&OwnedFd, &Stat, (&CStr, &str)) -> Result<bool> + 'a;

/// Remove one name and all that is inside it.
pub(super) fn erase(here: impl std::os::fd::AsFd, name: &CStr) -> Result<()> {
    let stat = statat(&here, name, AtFlags::SYMLINK_NOFOLLOW).map_err(Error::at_folder)?;
    let mut kind = AtFlags::empty();
    if is_folder(&stat) {
        empty(&folder(&here, name).map_err(Error::at_folder)?)?;
        kind = AtFlags::REMOVEDIR;
    }
    unlinkat(&here, name, kind).map_err(Error::at_folder)
}

fn empty(open: &OwnedFd) -> Result<()> {
    let names = Names::of(open).map_err(Error::at_folder)?;
    names.each().try_for_each(|name| erase(open, &name))
}

impl Access {
    /// The owner first: a change of the owner takes the set-group-ID bit away.
    pub(super) fn give(self, open: impl std::os::fd::AsFd, mode: u32) -> io::Result<()> {
        let (user, group) = (Uid::from_raw(self.owner), Gid::from_raw(self.group));
        fchown(&open, Some(user), Some(group))?;
        Ok(fchmod(&open, Mode::from_raw_mode(mode))?)
    }
}

/// The time of the last new content. A damaged drive can give one that no clock has: then it is 0.
fn time(stat: &Stat) -> Timespec {
    let nanoseconds = i64::try_from(stat.st_mtime_nsec).ok();
    let nanoseconds = nanoseconds.filter(|part| (0..1_000_000_000).contains(part));
    Timespec {
        tv_sec: nanoseconds.map_or(0, |_| stat.st_mtime),
        tv_nsec: nanoseconds.unwrap_or(0),
    }
}

/// Whether `staged` is a file with the size and the time of `was`.
pub(super) fn is_copy(staged: &Stat, was: &Stat) -> bool {
    FileType::from_raw_mode(staged.st_mode) == FileType::RegularFile
        && (staged.st_size, time(staged)) == (was.st_size, time(was))
}

/// Give a file or a folder the times that it has at the source.
pub(super) fn set_times(open: impl std::os::fd::AsFd, was: &rustix::fs::Stat) -> Result<()> {
    let times = Timestamps {
        last_access: time(was),
        last_modification: time(was),
    };
    futimens(open, &times).map_err(Error::at_folder)
}

pub(super) fn sync(file: &File) -> Result<()> {
    file.sync_all().map_err(Error::at_folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_that_no_clock_has_becomes_0() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("file");
        let file = File::create(&path).unwrap();
        let mut was = rustix::fs::stat(&path).unwrap();
        // The second one means "now" to the kernel.
        for nanoseconds in [1_000_000_001, 0x3fff_ffff] {
            was.st_mtime_nsec = nanoseconds;
            set_times(&file, &was).unwrap();
            let staged = rustix::fs::stat(&path).unwrap();
            assert_eq!((staged.st_mtime, staged.st_mtime_nsec), (0, 0));
            assert!(is_copy(&staged, &was));
        }
    }
}
