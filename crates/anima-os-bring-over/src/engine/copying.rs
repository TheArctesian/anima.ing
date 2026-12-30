//! One pass over a chosen folder that copies each file that is not safe yet.
mod tries;

use std::{
    collections::HashSet,
    ffi::CStr,
    fs::File,
    hash::{BuildHasher as _, RandomState},
    io::{self, Seek as _, Write as _},
    os::fd::{AsFd as _, BorrowedFd, OwnedFd},
};

use rustix::{
    fs::{
        Advice, AtFlags, FileType, Mode, OFlags, Stat, fadvise, fstat, mkdirat, openat, renameat,
        statat, unlinkat,
    },
    io::Errno,
};
use sha2::{Digest as _, Sha256};

use super::{
    Access, Amount, Finished, Pulse,
    again::{Again, Reading},
    folder,
    skips::Skips,
    staging::{PART, Staging, erase, set_times, staged_name, sync},
    survey::Tally,
    walk::{Found, Left, Visit, walk},
};
use crate::{Error, Result, path::SourcePath};
use tries::Miss;

const CHUNK: usize = 1 << 20;

type Sum = [u8; 32];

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
    finished: Finished,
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
        finished: Finished,
        pulse: &'a mut Pulse<'a>,
    ) -> Self {
        Self {
            staging,
            access,
            finished,
            pulse,
            folders: Vec::new(),
            buffer: vec![0; CHUNK],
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

    /// The file is in the list, and its copy is as it was then.
    fn is_safe(&self, found: &Found<'_>) -> bool {
        let staged = statat(self.here(), found.name, AtFlags::SYMLINK_NOFOLLOW);
        self.finished.has(found.path, &found.stat)
            && staged.is_ok_and(|staged| {
                FileType::from_raw_mode(staged.st_mode) == FileType::RegularFile
                    && content(&staged) == content(&found.stat)
            })
    }

    fn copy(
        &mut self,
        source: &mut File,
        was: &Stat,
        reading: Reading,
    ) -> std::result::Result<(), Miss> {
        let staging = &self.staging.open;
        match unlinkat(staging, PART, AtFlags::empty()) {
            Err(Errno::NOENT) => {}
            other => other.map_err(Error::at_folder)?,
        }
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        let part = openat(staging, PART, flags, Mode::RUSR | Mode::WUSR);
        let mut part = File::from(part.map_err(Error::at_folder)?);
        let (sum, bytes) = self.pour((source, reading), &mut part)?;
        let now = fstat(&*source).map_err(|_| Miss::Unread)?;
        if !same(was, &now) || i64::try_from(bytes) != Ok(was.st_size) {
            return Err(Miss::Changed);
        }
        let given = self.access.give(&part, self.access.file_mode);
        given.map_err(Error::at_folder)?;
        set_times(&part, was)?;
        sync(&part)?;
        if self.read_back(&mut part)? != sum {
            return Err(Miss::BadChecksum);
        }
        Ok(())
    }

    fn pour(
        &mut self,
        (source, reading): (&mut File, Reading),
        part: &mut File,
    ) -> std::result::Result<(Sum, u64), Miss> {
        source.rewind().map_err(|_| Miss::Unread)?;
        let (mut hash, mut bytes) = (Sha256::new(), 0);
        loop {
            let count = read(reading.file, source, &mut self.buffer).map_err(|_| Miss::Unread)?;
            if count == 0 {
                return Ok((hash.finalize().into(), bytes));
            }
            let chunk = &self.buffer[..count];
            hash.update(chunk);
            part.write_all(chunk).map_err(Error::at_folder)?;
            bytes += count as u64;
            let done = self.tally.found;
            (self.pulse)(Amount {
                files: done.files,
                bytes: done.bytes.saturating_add(bytes),
            })?;
        }
    }

    /// The hash of what the drive holds, and not of what the memory still knows.
    fn read_back(&mut self, part: &mut File) -> Result<Sum> {
        fadvise(&*part, 0, None, Advice::DontNeed).map_err(Error::at_folder)?;
        part.rewind().map_err(Error::at_folder)?;
        let mut hash = Sha256::new();
        loop {
            let count =
                read(Reading::SYSTEM.file, part, &mut self.buffer).map_err(Error::at_folder)?;
            if count == 0 {
                return Ok(hash.finalize().into());
            }
            hash.update(&self.buffer[..count]);
            (self.pulse)(self.tally.found)?;
        }
    }
}

impl Copying<'_> {
    fn keep(&mut self, found: &Found<'_>) -> Result<()> {
        let give = |this: &Self| renameat(&this.staging.open, PART, this.here(), found.name);
        match give(self) {
            // A folder had this name in an earlier pass.
            Err(Errno::ISDIR) => {
                erase(self.here(), found.name)?;
                give(self).map_err(Error::at_folder)?;
            }
            other => other.map_err(Error::at_folder)?,
        }
        self.finished.add(found.path, &found.stat)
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
        if !self.is_safe(&found) {
            if let Some(why) = self.fetch(&mut found, again)? {
                return self.left(found.path, why);
            }
            self.keep(&found)?;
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

fn read(
    read: fn(&mut File, &mut [u8]) -> io::Result<usize>,
    file: &mut File,
    buffer: &mut [u8],
) -> io::Result<usize> {
    loop {
        match read(file, buffer) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            other => return other,
        }
    }
}

fn size(stat: &Stat) -> u64 {
    u64::try_from(stat.st_size).unwrap_or(0)
}

fn content(stat: &Stat) -> (i64, i64, u64) {
    #[expect(
        clippy::useless_conversion,
        reason = "the nanoseconds have another type on another processor"
    )]
    let nanoseconds = u64::try_from(stat.st_mtime_nsec).unwrap_or(0);
    (stat.st_size, stat.st_mtime, nanoseconds)
}

/// Nothing wrote to the file and nothing took its place between the two looks.
fn same(was: &Stat, now: &Stat) -> bool {
    content(was) == content(now)
        && (was.st_ino, was.st_ctime, was.st_ctime_nsec)
            == (now.st_ino, now.st_ctime, now.st_ctime_nsec)
}
