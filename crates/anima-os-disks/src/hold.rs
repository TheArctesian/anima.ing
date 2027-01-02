//! A disk kept open while it is erased, so that a swapped or removed device is noticed.
use crate::{Error, Result, disks::Disk};
use std::{
    fs::{self, File},
    io::{Seek as _, SeekFrom},
    os::unix::fs::{FileExt as _, FileTypeExt as _, MetadataExt as _},
    path::Path,
};

const MIB: u64 = 1024 * 1024;

/// What the open device and its path report.
#[derive(Debug, PartialEq, Eq)]
struct Observed {
    block: bool,
    held: String,
    path: String,
    size: u64,
}

pub(crate) fn number(rdev: u64) -> String {
    format!("{}:{}", rustix::fs::major(rdev), rustix::fs::minor(rdev))
}

/// The open device is the confirmed disk, and the path still names it.
fn same_disk(expected_number: Option<&str>, expected_size: u64, seen: &Observed) -> Result<()> {
    if !seen.block
        || expected_number != Some(seen.held.as_str())
        || seen.held != seen.path
        || seen.size != expected_size
    {
        return Err(Error::Refused(
            "The selected disk changed while it was held; no further disk writes are allowed.",
        ));
    }
    Ok(())
}

/// Byte ranges that old signatures can survive in after the table is gone:
/// the head (tables, first partition starts), each later partition start and the tail.
fn regions(size: u64, later_starts_mib: &[u64]) -> Vec<(u64, u64)> {
    let mut found = vec![(0, 2 * MIB)];
    found.extend(later_starts_mib.iter().map(|start| (start * MIB, MIB)));
    found.push((size.saturating_sub(2 * MIB), 2 * MIB));
    found.retain(|(start, length)| start.saturating_add(*length) <= size);
    found
}

pub struct Hold {
    file: File,
    expected: Disk,
}

impl Hold {
    /// Open the disk. `exclusive` also fails when anything else has claimed it
    /// (mounted, md, device-mapper), which proves that the old layers are stopped.
    ///
    /// # Errors
    /// The disk cannot be opened, or is not the reviewed one.
    pub fn open(disk: &Disk, exclusive: bool) -> Result<Self> {
        let mut flags = rustix::fs::OFlags::RDWR | rustix::fs::OFlags::CLOEXEC;
        if exclusive {
            flags |= rustix::fs::OFlags::EXCL;
        }
        let file = File::from(
            rustix::fs::open(Path::new(&disk.path), flags, rustix::fs::Mode::empty())
                .map_err(std::io::Error::from)?,
        );
        let hold = Self {
            file,
            expected: disk.clone(),
        };
        hold.verify()?;
        Ok(hold)
    }

    /// The held disk is the one in this list entry.
    #[must_use]
    pub fn is(&self, listed: &Disk) -> bool {
        listed.identity() == self.expected.identity() && listed.wwn == self.expected.wwn
    }

    /// # Errors
    /// The path or the open device is no longer the reviewed disk.
    pub fn verify(&self) -> Result<()> {
        let held = self.file.metadata()?;
        let path = fs::symlink_metadata(Path::new(&self.expected.path))?;
        let mut file = &self.file;
        let size = file.seek(SeekFrom::End(0))?;
        same_disk(
            self.expected.number.as_deref(),
            self.expected.size,
            &Observed {
                block: held.file_type().is_block_device() && path.file_type().is_block_device(),
                held: number(held.rdev()),
                path: number(path.rdev()),
                size,
            },
        )?;
        Ok(())
    }

    pub(crate) fn zero(&self, later_starts_mib: &[u64]) -> Result<()> {
        self.verify()?;
        for (start, length) in regions(self.expected.size, later_starts_mib) {
            self.zero_range(start, length)?;
        }
        self.file.sync_all()?;
        Ok(())
    }

    /// Clear the table alone and wait for the drive, so that a power cut later in the erase never
    /// leaves one old partition without its neighbours.
    pub(crate) fn zero_table(&self) -> Result<()> {
        self.verify()?;
        self.zero_range(0, MIB.min(self.expected.size))?;
        self.file.sync_all()?;
        Ok(())
    }

    /// Clear the first MiB of an old partition, or less when the disk ends before it.
    pub(crate) fn zero_start(&self, start: u64) -> Result<()> {
        self.zero_range(start, MIB.min(self.expected.size.saturating_sub(start)))
    }

    fn zero_range(&self, start: u64, length: u64) -> Result<()> {
        let zeros = vec![0_u8; usize::try_from(MIB).unwrap_or(1 << 20)];
        let mut at = start;
        while at < start + length {
            let part = usize::try_from((start + length - at).min(MIB)).unwrap_or(zeros.len());
            self.file.write_all_at(&zeros[..part], at)?;
            at += MIB;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Observed, regions, same_disk};

    fn seen(held: &str, path: &str, size: u64) -> Observed {
        Observed {
            block: true,
            held: held.into(),
            path: path.into(),
            size,
        }
    }

    #[test]
    fn regions_cover_head_later_starts_and_tail() {
        let mib = 1024 * 1024;
        let found = regions(64 * 1024 * mib, &[1025]);
        assert_eq!(found[0], (0, 2 * mib));
        assert!(found.contains(&(1025 * mib, mib)));
        assert_eq!(found.last(), Some(&(64 * 1024 * mib - 2 * mib, 2 * mib)));
    }

    #[test]
    fn regions_never_pass_the_end_of_a_small_disk() {
        assert_eq!(regions(1024 * 1024, &[1025]), Vec::<(u64, u64)>::new());
    }

    #[test]
    fn held_disk_must_match_the_confirmed_disk_and_its_path() {
        assert!(same_disk(Some("8:0"), 100, &seen("8:0", "8:0", 100)).is_ok());
        assert!(same_disk(Some("8:0"), 100, &seen("8:16", "8:16", 100)).is_err());
        assert!(same_disk(Some("8:0"), 100, &seen("8:0", "8:16", 100)).is_err());
        assert!(same_disk(Some("8:0"), 100, &seen("8:0", "8:0", 99)).is_err());
        assert!(same_disk(None, 100, &seen("8:0", "8:0", 100)).is_err());
        let mut file = seen("8:0", "8:0", 100);
        file.block = false;
        assert!(same_disk(Some("8:0"), 100, &file).is_err());
    }
}
