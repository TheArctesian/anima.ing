//! The files of a copy that are safe on the drive already, so that a copy goes on where it stopped.
//!
//! A program can give a file new bytes and its old time. Only the time of the last change shows
//! this, and not every source keeps a true one. Where it is not sure, a file from an earlier run is
//! read again at the source, and its hash must be the one from before.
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
/// The SHA-256 of all bytes of a file.
pub type Sum = [u8; 32];
/// 32 digits and a line end.
const LINE: usize = 33;
const UNSAVED: u32 = 256;

/// One line for each file: a mark of its path with its state at the source, or with its hash. The
/// list holds no name.
pub struct Finished {
    marks: HashSet<Mark>,
    /// What this run read itself, from a source whose times prove nothing.
    now: HashSet<Mark>,
    /// The source notes each change of a file, and no program can set that time.
    pub true_times: bool,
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
            now: HashSet::new(),
            true_times: false,
            list,
            unsaved: 0,
        })
    }

    /// An old format keeps only whole seconds. Two changes can then have the same time.
    #[must_use]
    pub fn proves(&self, stat: &Stat) -> bool {
        self.true_times && stat.st_ctime_nsec != 0
    }

    /// The file is safe, and it is still the one that was read.
    #[must_use]
    pub fn has(&self, path: &str, stat: &Stat) -> bool {
        let marks = if self.proves(stat) {
            &self.marks
        } else {
            &self.now
        };
        marks.contains(&mark(path, stat))
    }

    /// This path was safe with these bytes in an earlier run.
    #[must_use]
    pub fn had(&self, path: &str, sum: &Sum) -> bool {
        self.marks.contains(&mark_of_bytes(path, sum))
    }

    /// The source can have been elsewhere since the last pass.
    pub fn forget_this_run(&mut self) {
        self.now.clear();
    }

    /// Call this only when the file is safe on the drive.
    ///
    /// # Errors
    /// The list cannot be written.
    pub fn add(&mut self, path: &str, stat: &Stat, sum: &Sum) -> Result<()> {
        let mut mark = mark(path, stat);
        if !self.proves(stat) {
            self.now.insert(mark);
            mark = mark_of_bytes(path, sum);
        }
        if self.marks.contains(&mark) {
            return Ok(());
        }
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
    hash.update(stat.st_ctime.to_le_bytes());
    hash.update(stat.st_ctime_nsec.to_le_bytes());
    // Two files of one moment can change their names.
    hash.update(stat.st_ino.to_le_bytes());
    half(hash)
}

fn mark_of_bytes(path: &str, sum: &Sum) -> Mark {
    half(
        Sha256::new()
            .chain_update(path)
            .chain_update([1])
            .chain_update(sum),
    )
}

fn half(hash: Sha256) -> Mark {
    let mut mark = [0; 16];
    mark.copy_from_slice(&hash.finalize()[..16]);
    mark
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUM: Sum = [7; 32];

    fn list(path: &Path) -> Finished {
        let mut finished = Finished::open(path).unwrap();
        finished.true_times = true;
        finished
    }

    #[test]
    fn the_list_survives_a_torn_line_and_sees_a_changed_file() {
        let folder = tempfile::tempdir().unwrap();
        let (path, file) = (folder.path().join("list"), folder.path().join("file"));
        std::fs::write(&file, "one").unwrap();
        let stat = rustix::fs::stat(&file).unwrap();
        let mut finished = list(&path);
        finished.add("a", &stat, &SUM).unwrap();
        finished.add("b", &stat, &SUM).unwrap();
        drop(finished);

        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes.len(), 2 * LINE);
        std::fs::write(&path, &bytes[..LINE + 9]).unwrap();
        let mut finished = list(&path);
        assert!(finished.has("a", &stat) && !finished.has("b", &stat));
        finished.add("c", &stat, &SUM).unwrap();
        drop(finished);
        let finished = list(&path);
        assert!(finished.has("a", &stat) && finished.has("c", &stat));

        std::fs::write(&file, "other").unwrap();
        assert!(!finished.has("a", &rustix::fs::stat(&file).unwrap()));
    }

    #[test]
    fn a_time_that_proves_nothing_counts_only_in_the_run_that_read_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("list");
        std::fs::write(folder.path().join("file"), "one").unwrap();
        let mut stat = rustix::fs::stat(folder.path().join("file")).unwrap();
        for (true_times, nanoseconds) in [(false, 5), (true, 0)] {
            stat.st_ctime_nsec = nanoseconds;
            let mut finished = Finished::open(&path).unwrap();
            finished.true_times = true_times;
            finished.add("a", &stat, &SUM).unwrap();
            assert!(finished.has("a", &stat));
            finished.forget_this_run();
            assert!(!finished.has("a", &stat));

            let mut finished = Finished::open(&path).unwrap();
            finished.true_times = true_times;
            assert!(!finished.has("a", &stat));
            assert!(finished.had("a", &SUM) && !finished.had("a", &[8; 32]));
            assert!(!finished.had("b", &SUM));
        }
    }

    /// Two files that one program unpacked at once, in folders that change their names.
    #[test]
    fn another_file_with_the_same_times_is_not_the_same() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("file"), "one").unwrap();
        let mut stat = rustix::fs::stat(folder.path().join("file")).unwrap();
        stat.st_ctime_nsec = 5;
        let mut finished = list(&folder.path().join("list"));
        finished.add("a", &stat, &SUM).unwrap();
        assert!(finished.has("a", &stat));
        stat.st_ino += 1;
        assert!(!finished.has("a", &stat));
    }
}
