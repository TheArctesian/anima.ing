//! The bytes of one file: from the source to the drive of this server, and back from there.
use std::{
    fs::File,
    io::{self, Seek as _, Write as _},
};

use rustix::{
    fs::{Advice, Stat, fadvise, fstat},
    io::Errno,
};
use sha2::{Digest as _, Sha256};

use super::{Copying, same, size, tries::Miss};
use crate::{
    Error, Result,
    engine::{Amount, Sum, again::Reading},
};

pub(super) const CHUNK: usize = 1 << 20;

impl Copying<'_> {
    /// Read a file whole, into `part` if there is one. Nothing changed it in between.
    pub(super) fn pour(
        &mut self,
        (source, was, reading): (&mut File, &Stat, Reading),
        mut part: Option<&mut File>,
    ) -> std::result::Result<Sum, Miss> {
        source.rewind().map_err(|error| unread(&error))?;
        let (mut hash, mut bytes) = (Sha256::new(), 0);
        loop {
            let count = read(reading.file, source, &mut self.buffer);
            let count = count.map_err(|error| unread(&error))?;
            if count == 0 {
                break;
            }
            bytes += count as u64;
            // A server can send bytes without end.
            if bytes > size(was) {
                return Err(Miss::Changed);
            }
            let chunk = &self.buffer[..count];
            hash.update(chunk);
            if let Some(part) = &mut part {
                part.write_all(chunk).map_err(Error::at_folder)?;
            }
            let done = self.tally.found;
            (self.pulse)(Amount {
                files: done.files,
                bytes: done.bytes.saturating_add(bytes),
            })?;
        }
        let now = fstat(&*source).map_err(Miss::Unread)?;
        if !same(was, &now) || bytes != size(was) {
            return Err(Miss::Changed);
        }
        Ok(hash.finalize().into())
    }

    /// The hash of what the drive holds, and not of what the memory still knows.
    pub(super) fn read_back(&mut self, part: &mut File) -> Result<Sum> {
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

fn unread(error: &io::Error) -> Miss {
    Miss::Unread(Errno::from_io_error(error).unwrap_or(Errno::IO))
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
