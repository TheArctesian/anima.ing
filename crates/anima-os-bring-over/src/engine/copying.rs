//! One pass over a chosen folder that copies each file that is not safe yet.
use std::{
    ffi::CStr,
    fs::File,
    io::{self, Read as _, Seek as _, Write as _},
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
    Access, Amount, Finished, Pulse, folder,
    staging::{PART, Staging, set_times, staged_name, sync},
    walk::{Found, Left, Skips, Visit, walk},
};
use crate::{Error, Result, path::SourcePath};

/// How often a file that changes, or that the drive gives back wrong, is copied again.
const TRIES: u32 = 3;
const CHUNK: usize = 1 << 20;

type Sum = [u8; 32];

pub struct Copying<'a> {
    staging: &'a Staging,
    access: Access,
    finished: Finished,
    pulse: &'a mut Pulse<'a>,
    /// The open folders at this server, from the top one to the present one.
    folders: Vec<OwnedFd>,
    buffer: Vec<u8>,
    pub done: Amount,
    /// What stayed at the source in this pass.
    pub left: u64,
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
            done: Amount::default(),
            left: 0,
        }
    }

    /// Copy all that is inside `top` into the staged folder with the number `index`.
    ///
    /// # Errors
    /// One side fails or a person stops the copy. The same call later goes on with the rest.
    pub fn bring(
        &mut self,
        index: usize,
        top: OwnedFd,
        (path, skip): (&SourcePath, &[SourcePath]),
    ) -> Result<()> {
        let was = fstat(&top).map_err(Error::at_source)?;
        self.folders.clear();
        self.enter(&staged_name(index)?)?;
        let walked = walk(top, path, &mut Skips::new(skip), self);
        self.finished.save()?;
        walked?;
        self.leave(&was)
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

    fn copy(&mut self, source: &mut File, was: &Stat) -> Result<()> {
        let staging = &self.staging.open;
        match unlinkat(staging, PART, AtFlags::empty()) {
            Err(Errno::NOENT) => {}
            other => other.map_err(Error::at_folder)?,
        }
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        let part = openat(staging, PART, flags, Mode::RUSR | Mode::WUSR);
        let mut part = File::from(part.map_err(Error::at_folder)?);
        let (sum, bytes) = self.pour(source, &mut part)?;
        let now = fstat(&*source).map_err(Error::at_source)?;
        if !same(was, &now) || i64::try_from(bytes) != Ok(was.st_size) {
            return Err(Error::SourceChanged);
        }
        let given = self.access.give(&part, self.access.file_mode);
        given.map_err(Error::at_folder)?;
        set_times(&part, was)?;
        sync(&part)?;
        if self.read_back(&mut part)? != sum {
            return Err(Error::BadChecksum);
        }
        Ok(())
    }

    fn pour(&mut self, source: &mut File, part: &mut File) -> Result<(Sum, u64)> {
        source.rewind().map_err(Error::at_source)?;
        let (mut hash, mut bytes) = (Sha256::new(), 0);
        loop {
            let count = read(source, &mut self.buffer).map_err(Error::at_source)?;
            if count == 0 {
                return Ok((hash.finalize().into(), bytes));
            }
            let chunk = &self.buffer[..count];
            hash.update(chunk);
            part.write_all(chunk).map_err(Error::at_folder)?;
            bytes += count as u64;
            (self.pulse)(Amount {
                files: self.done.files,
                bytes: self.done.bytes.saturating_add(bytes),
            })?;
        }
    }

    /// The hash of what the drive holds, and not of what the memory still knows.
    fn read_back(&mut self, part: &mut File) -> Result<Sum> {
        fadvise(&*part, 0, None, Advice::DontNeed).map_err(Error::at_folder)?;
        part.rewind().map_err(Error::at_folder)?;
        let mut hash = Sha256::new();
        loop {
            let count = read(part, &mut self.buffer).map_err(Error::at_folder)?;
            if count == 0 {
                return Ok(hash.finalize().into());
            }
            hash.update(&self.buffer[..count]);
            (self.pulse)(self.done)?;
        }
    }
}

impl Visit for Copying<'_> {
    fn enter(&mut self, name: &CStr) -> Result<()> {
        match mkdirat(self.here(), name, Mode::RWXU) {
            // From an earlier pass.
            Err(Errno::EXIST) => {}
            other => other.map_err(Error::at_folder)?,
        }
        let open = match folder(self.here(), name) {
            // A file had this name in an earlier pass.
            Err(Errno::NOTDIR) => return Err(Error::SourceChanged),
            other => other.map_err(Error::at_folder)?,
        };
        let given = self.access.give(&open, self.access.folder_mode);
        given.map_err(Error::at_folder)?;
        self.folders.push(open);
        Ok(())
    }

    fn leave(&mut self, was: &Stat) -> Result<()> {
        // The last new name inside it changed its time.
        self.folders
            .pop()
            .map_or(Ok(()), |open| set_times(open, was))
    }

    fn file(&mut self, mut found: Found<'_>) -> Result<()> {
        if self.is_safe(&found) {
            self.done.add(size(&found.stat));
            return (self.pulse)(self.done);
        }
        let mut tries = 1;
        loop {
            match self.copy(&mut found.file, &found.stat) {
                Err(Error::SourceChanged | Error::BadChecksum) if tries < TRIES => tries += 1,
                other => break other?,
            }
            found.stat = fstat(&found.file).map_err(Error::at_source)?;
        }
        match renameat(&self.staging.open, PART, self.here(), found.name) {
            // A folder had this name in an earlier pass.
            Err(Errno::ISDIR) => return Err(Error::SourceChanged),
            other => other.map_err(Error::at_folder)?,
        }
        self.finished.add(found.path, &found.stat)?;
        self.done.add(size(&found.stat));
        (self.pulse)(self.done)
    }

    fn left(&mut self, _: &str, _: Left) -> Result<()> {
        self.left += 1;
        (self.pulse)(self.done)
    }
}

fn read(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    loop {
        match file.read(buffer) {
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
