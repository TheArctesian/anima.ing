//! One pass over a chosen folder that copies each file that is not safe yet.
mod bytes;
mod tries;

use std::{
    collections::HashSet,
    ffi::CStr,
    fs::File,
    hash::{BuildHasher as _, RandomState},
    os::fd::{AsFd as _, BorrowedFd, OwnedFd},
};

use rustix::{
    fs::{
        AtFlags, FileType, Mode, OFlags, Stat, fstat, mkdirat, openat, renameat, statat, syncfs,
        unlinkat,
    },
    io::Errno,
};

use super::{
    Access, Finished, Pulse,
    again::{Again, Reading},
    folder,
    skips::Skips,
    staging::{PART, Staging, erase, is_copy, set_times, staged_name, sync},
    survey::Tally,
    walk::{Found, Left, Visit, walk},
};
use crate::{Error, Result, path::SourcePath};
use tries::Miss;

/// The SHA-256 of all bytes of a file.
type Sum = [u8; 32];

/// Where the bytes of a file are that is safe now.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Safe {
    /// In `PART`.
    New,
    /// In the copy from an earlier pass.
    Staged,
}

/// The files and folders that one pass met, by a hash of the path.
#[derive(Default)]
struct Met {
    paths: HashSet<u64>,
    key: RandomState,
}

impl Met {
    fn add(&mut self, path: &str) {
        self.paths.insert(self.key.hash_one(path));
    }

    fn has(&self, path: &str) -> bool {
        self.paths.contains(&self.key.hash_one(path))
    }
}

pub struct Copying<'a> {
    staging: &'a Staging,
    access: Access,
    pub finished: &'a mut Finished,
    pulse: &'a mut Pulse<'a>,
    /// The open folders at this server, from the top one to the present one.
    folders: Vec<OwnedFd>,
    buffer: Vec<u8>,
    met: Met,
    /// What is safe here, and what stayed at the source in this pass.
    pub tally: Tally,
}

impl<'a> Copying<'a> {
    #[must_use]
    pub fn new(
        staging: &'a Staging,
        access: Access,
        finished: &'a mut Finished,
        pulse: &'a mut Pulse<'a>,
    ) -> Self {
        Self {
            staging,
            access,
            finished,
            pulse,
            folders: Vec::new(),
            buffer: vec![0; bytes::CHUNK],
            met: Met::default(),
            tally: Tally::default(),
        }
    }

    /// Copy all that is inside `top` into the staged folder with the number `index`.
    ///
    /// # Errors
    /// One side fails or a person stops the copy. The same call later goes on with the rest.
    pub fn bring(
        &mut self,
        index: usize,
        (top, path): (OwnedFd, &SourcePath),
        (skips, again): (&mut Skips<'_>, &mut Again<'_>),
    ) -> Result<()> {
        let was = fstat(&top).map_err(Error::at_source)?;
        self.folders.clear();
        self.enter(path.as_str(), &staged_name(index)?)?;
        let walked = walk(top, path, (skips, again), self);
        self.finished.save()?;
        if walked == Err(Error::FolderFull) {
            // The room of a part is for the other people who use the folder.
            let _ = unlinkat(&self.staging.open, PART, AtFlags::empty());
            // Only then the limit counts it no more.
            let _ = syncfs(&self.staging.open);
        }
        walked?;
        self.leave(&was)
    }

    /// Erase what earlier passes copied into the folder `index` and this one did not meet: the
    /// person did not agree to it. Call this only before the files get their names.
    ///
    /// # Errors
    /// The private folder cannot be changed.
    pub fn sweep(&self, index: usize, path: &SourcePath) -> Result<u64> {
        let met = |path: &str| self.met.has(path);
        self.staging.sweep(index, path.as_str(), &met)
    }

    fn here(&self) -> BorrowedFd<'_> {
        self.folders.last().unwrap_or(&self.staging.open).as_fd()
    }

    /// What an earlier pass left at this name.
    fn staged(&self, name: &CStr) -> Option<Stat> {
        statat(self.here(), name, AtFlags::SYMLINK_NOFOLLOW).ok()
    }

    fn has_copy(&self, found: &Found<'_>) -> bool {
        let staged = self.staged(found.name);
        staged.is_some_and(|staged| is_copy(&staged, &found.stat))
    }

    /// The hash of the copy from an earlier pass. `None`: the drive does not give it back, so the
    /// file is copied again.
    fn staged_sum(&mut self, name: &CStr) -> Result<Option<Sum>> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let Ok(open) = openat(self.here(), name, flags, Mode::empty()) else {
            return Ok(None);
        };
        match self.read_back(&mut open.into()) {
            Err(stop @ Error::Stopped(_)) => Err(stop),
            other => Ok(other.ok()),
        }
    }

    /// Bring the bytes of a file into `PART`, unless the copy from an earlier pass has the same.
    fn copy(&mut self, found: &mut Found<'_>, reading: Reading) -> std::result::Result<Safe, Miss> {
        let was = found.stat;
        if !self.finished.proves(&was) && self.has_copy(found) {
            let sum = self.pour((&mut found.file, &was, reading), None)?;
            if self.staged_sum(found.name)? == Some(sum) {
                return Ok(Safe::Staged);
            }
        }
        let staging = &self.staging.open;
        match unlinkat(staging, PART, AtFlags::empty()) {
            Err(Errno::NOENT) => {}
            other => other.map_err(Error::at_folder)?,
        }
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        let part = openat(staging, PART, flags, Mode::RUSR | Mode::WUSR);
        let mut part = File::from(part.map_err(Error::at_folder)?);
        let sum = self.pour((&mut found.file, &was, reading), Some(&mut part))?;
        let given = self.access.give(&part, self.access.file_mode);
        given.map_err(Error::at_folder)?;
        set_times(&part, &was)?;
        sync(&part)?;
        if self.read_back(&mut part)? != sum {
            return Err(Miss::BadChecksum);
        }
        Ok(Safe::New)
    }
}

impl Copying<'_> {
    fn keep(&mut self, found: &Found<'_>, safe: Safe) -> Result<()> {
        if safe == Safe::New {
            self.name_part(found)?;
        }
        self.finished.add(found.path, &found.stat)
    }

    fn name_part(&self, found: &Found<'_>) -> Result<()> {
        let give = |this: &Self| renameat(&this.staging.open, PART, this.here(), found.name);
        match give(self) {
            // A folder had this name in an earlier pass.
            Err(Errno::ISDIR) => {
                erase(self.here(), found.name)?;
                give(self).map_err(Error::at_folder)
            }
            other => other.map_err(Error::at_folder),
        }
    }
}

impl Visit for Copying<'_> {
    fn enter(&mut self, path: &str, name: &CStr) -> Result<()> {
        let make = |this: &Self| match mkdirat(this.here(), name, Mode::RWXU) {
            // From an earlier pass.
            Err(Errno::EXIST) => Ok(()),
            other => other.map_err(Error::at_folder),
        };
        make(self)?;
        let open = match folder(self.here(), name) {
            // A file had this name in an earlier pass.
            Err(Errno::NOTDIR) => {
                erase(self.here(), name)?;
                make(self)?;
                folder(self.here(), name).map_err(Error::at_folder)?
            }
            other => other.map_err(Error::at_folder)?,
        };
        let given = self.access.give(&open, self.access.folder_mode);
        given.map_err(Error::at_folder)?;
        self.folders.push(open);
        self.met.add(path);
        Ok(())
    }

    fn leave(&mut self, was: &Stat) -> Result<()> {
        // The last new name inside it changed its time.
        self.folders
            .pop()
            .map_or(Ok(()), |open| set_times(open, was))
    }

    fn file(&mut self, mut found: Found<'_>, again: &mut Again<'_>) -> Result<()> {
        if let Some(why) = again.known(found.path) {
            return self.left(found.path, why);
        }
        let is_safe = self.finished.has(found.path, &found.stat) && self.has_copy(&found);
        if !is_safe {
            let safe = match self.fetch(&mut found, again)? {
                Ok(safe) => safe,
                Err(why) => return self.left(found.path, why),
            };
            let old = self.staged(found.name).filter(is_file);
            if old.is_some_and(|old| old.st_size != found.stat.st_size) {
                again.changed(found.path);
                // A log would make the job ask for ever.
                if let Some(why) = again.known(found.path) {
                    return self.left(found.path, why);
                }
            }
            self.keep(&found, safe)?;
        }
        self.met.add(found.path);
        self.tally.file(found.path, size(&found.stat))?;
        (self.pulse)(self.tally.found)
    }

    fn left(&mut self, path: &str, why: Left) -> Result<()> {
        self.tally.left(path, why);
        (self.pulse)(self.tally.found)
    }
}

fn is_file(stat: &Stat) -> bool {
    FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
}

fn size(stat: &Stat) -> u64 {
    u64::try_from(stat.st_size).unwrap_or(0)
}

/// Nothing wrote to the file and nothing took its place between the two looks.
fn same(was: &Stat, now: &Stat) -> bool {
    (was.st_size, was.st_mtime, was.st_mtime_nsec) == (now.st_size, now.st_mtime, now.st_mtime_nsec)
        && (was.st_ino, was.st_ctime, was.st_ctime_nsec)
            == (now.st_ino, now.st_ctime, now.st_ctime_nsec)
}
