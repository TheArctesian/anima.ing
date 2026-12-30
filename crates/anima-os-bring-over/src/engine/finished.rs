//! The files of a copy that are safe on the drive already, so that a copy goes on where it stopped.
use std::{
    collections::HashSet,
    fs::{File, OpenOptions},
    io::{self, BufRead as _, BufReader, Seek as _, Write as _},
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
};

use rustix::fs::Stat;
use sha2::{Digest as _, Sha256};

use crate::{Error, Result};

type Mark = [u8; 16];
/// 32 digits and a line end.
const LINE: usize = 33;
const UNSAVED: u32 = 256;

/// One line for each file: a mark of its path, its size and its time. The list holds no name.
pub struct Finished {
    marks: HashSet<Mark>,
    list: File,
    unsaved: u32,
}

impl Finished {
    /// # Errors
    /// The list cannot be read or written.
    pub fn open(path: &Path) -> Result<Self> {
        Self::read(path).map_err(Error::at_records)
    }

    fn read(path: &Path) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).read(true).write(true);
        let mut list = options.mode(0o600).open(path)?;
        let mut marks = HashSet::new();
        let mut reader = BufReader::new(&list);
        let (mut line, mut whole) = (Vec::with_capacity(LINE), 0);
        // A power loss can leave a part of the last lines. What follows them is not used.
        while reader.read_until(b'\n', &mut line)? == LINE {
            let Some(mark) = mark_in(&line) else { break };
            marks.insert(mark);
            whole += LINE as u64;
            line.clear();
        }
        list.set_len(whole)?;
        list.seek(io::SeekFrom::End(0))?;
        Ok(Self {
            marks,
            list,
            unsaved: 0,
        })
    }

    #[must_use]
    pub fn has(&self, path: &str, stat: &Stat) -> bool {
        self.marks.contains(&mark(path, stat))
    }

    /// Call this only when the file is safe on the drive.
    ///
    /// # Errors
    /// The list cannot be written.
    pub fn add(&mut self, path: &str, stat: &Stat) -> Result<()> {
        let mark = mark(path, stat);
        let line = format!("{:032x}\n", u128::from_be_bytes(mark));
        self.list
            .write_all(line.as_bytes())
            .map_err(Error::at_records)?;
        self.marks.insert(mark);
        self.unsaved += 1;
        // A lost line only means that its file is copied again.
        if self.unsaved == UNSAVED {
            self.save()?;
        }
        Ok(())
    }

    /// # Errors
    /// The list cannot be written.
    pub fn save(&mut self) -> Result<()> {
        self.unsaved = 0;
        self.list.sync_data().map_err(Error::at_records)
    }
}

fn mark_in(line: &[u8]) -> Option<Mark> {
    let digits = std::str::from_utf8(line).ok()?.strip_suffix('\n')?;
    let plain = digits.bytes().all(|digit| digit.is_ascii_hexdigit());
    let number = u128::from_str_radix(digits, 16).ok()?;
    plain.then(|| number.to_be_bytes())
}

fn mark(path: &str, stat: &Stat) -> Mark {
    let mut hash = Sha256::new();
    hash.update(path.as_bytes());
    hash.update([0]);
    hash.update(stat.st_size.to_le_bytes());
    hash.update(stat.st_mtime.to_le_bytes());
    hash.update(stat.st_mtime_nsec.to_le_bytes());
    let mut mark = [0; 16];
    mark.copy_from_slice(&hash.finalize()[..16]);
    mark
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_survives_a_torn_line_and_sees_a_changed_file() {
        let folder = tempfile::tempdir().unwrap();
        let (list, file) = (folder.path().join("list"), folder.path().join("file"));
        std::fs::write(&file, "one").unwrap();
        let stat = rustix::fs::stat(&file).unwrap();
        let mut finished = Finished::open(&list).unwrap();
        finished.add("a", &stat).unwrap();
        finished.add("b", &stat).unwrap();
        drop(finished);

        let bytes = std::fs::read(&list).unwrap();
        assert_eq!(bytes.len(), 2 * LINE);
        std::fs::write(&list, &bytes[..LINE + 9]).unwrap();
        let mut finished = Finished::open(&list).unwrap();
        assert!(finished.has("a", &stat) && !finished.has("b", &stat));
        finished.add("c", &stat).unwrap();
        drop(finished);
        let finished = Finished::open(&list).unwrap();
        assert!(finished.has("a", &stat) && finished.has("c", &stat));

        std::fs::write(&file, "other").unwrap();
        assert!(!finished.has("a", &rustix::fs::stat(&file).unwrap()));
    }
}
