//! Readers of the mount table: which mount points hold a read-only file system (MET-002, MET-027).
//! A read-only file system (an `OSTree` composefs root, a mounted disk image, a cryptex) always
//! reads as full and the operator cannot fill it, so it is not a disk and not a mount of a drive.

use std::collections::BTreeMap;

use super::{Disk, Drive, label, lines};

/// The mount points of one mount table whose file system is read-only. When one point is
/// mounted over, the last line wins: it is the one that `df` reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadOnly(BTreeMap<String, bool>);

impl ReadOnly {
    /// Linux `/proc/mounts`: device, mount point (with `\040`-style escapes), type, options.
    #[must_use]
    pub fn linux(output: &[u8]) -> Self {
        Self::of(lines(output).filter_map(|line| {
            let mut words = line.split_whitespace();
            let mount = unescape(words.nth(1)?)?;
            let options = words.nth(1)?;
            Some((mount, options.split(',').any(|option| option == "ro")))
        }))
    }

    /// Linux `/proc/self/mountinfo`, by the state of each file system and not of its mount: in the
    /// sandbox of the daemon's unit every mount is read-only, and the file system is not.
    #[must_use]
    pub fn linux_file_systems(output: &[u8]) -> Self {
        Self::of(lines(output).filter_map(|line| {
            let (mount, file_system) = line.split_once(" - ")?;
            let mount = unescape(mount.split_whitespace().nth(4)?)?;
            let options = file_system.split_whitespace().nth(2)?;
            Some((mount, options.split(',').any(|option| option == "ro")))
        }))
    }

    /// macOS `mount`: `<device> on <mount point> (<type>, <option>, ...)`.
    #[must_use]
    pub fn macos(output: &[u8]) -> Self {
        Self::of(lines(output).filter_map(|line| {
            let (_, rest) = line.split_once(" on ")?;
            let (mount, options) = rest.trim_end().rsplit_once(" (")?;
            let options = options.strip_suffix(')')?;
            let read_only = options
                .split(',')
                .any(|option| option.trim() == "read-only");
            Some((mount.to_owned(), read_only))
        }))
    }

    fn of(rows: impl Iterator<Item = (String, bool)>) -> Self {
        Self(rows.filter(|(mount, _)| label(mount).is_some()).collect())
    }

    /// Whether the file system at `mount` is read-only; a mount the table does not list is not.
    #[must_use]
    pub fn is_read_only(&self, mount: &str) -> bool {
        self.0.get(mount).copied().unwrap_or(false)
    }

    /// The disks whose file system can be written.
    #[must_use]
    pub fn writable_disks(&self, mut disks: Vec<Disk>) -> Vec<Disk> {
        disks.retain(|disk| !self.is_read_only(&disk.mount));
        disks
    }

    /// The drives, each with only its writable mounts.
    #[must_use]
    pub fn writable_drives(&self, mut drives: Vec<Drive>) -> Vec<Drive> {
        for drive in &mut drives {
            drive.mounts.retain(|mount| !self.is_read_only(mount));
        }
        drives
    }
}

/// The kernel writes a space, tab, newline and backslash in a mount point as three octal digits.
fn unescape(field: &str) -> Option<String> {
    let mut text = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(at) = rest.find('\\') {
        text.push_str(&rest[..at]);
        let digits = rest.get(at + 1..at + 4)?;
        text.push(char::from(u8::from_str_radix(digits, 8).ok()?));
        rest = &rest[at + 4..];
    }
    text.push_str(rest);
    Some(text)
}
