//! What the folders need from the drive.
use crate::{Result, reserve::Space};
use rustix::fs::Stat;
use std::{
    collections::HashMap,
    ffi::{CStr, CString},
    os::fd::{AsRawFd as _, BorrowedFd},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snapshot {
    ReadOnly,
    Writable,
}

/// A name in an open directory, so that no link or rename can lead outside it.
#[derive(Clone, Copy)]
pub struct Place<'a> {
    pub directory: BorrowedFd<'a>,
    pub name: &'a CStr,
}

/// The names in a directory, without itself and the one above.
pub type Names = Box<dyn Iterator<Item = rustix::io::Result<CString>>>;

/// A path to an open directory for a program that takes only paths. No rename or link changes
/// what it names.
pub fn path_of(directory: BorrowedFd<'_>) -> PathBuf {
    format!("/proc/{}/fd/{}", std::process::id(), directory.as_raw_fd()).into()
}

/// What the drive counts for a volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub used: u64,
    /// The bytes that no other volume holds.
    pub alone: u64,
}

pub trait Volumes {
    fn create(&self, volume: &Path) -> Result<()>;
    fn snapshot(&self, from: &Path, to: &Path, kind: Snapshot) -> Result<()>;
    /// Fails when the volume still holds another one.
    fn delete(&self, volume: &Path) -> Result<()>;
    /// Whether the volume holds other volumes, which its owner made without asking.
    fn nested(&self, volume: &Path) -> Result<bool>;
    /// Whether a directory is the top of a volume.
    fn is_volume(&self, directory: &Stat) -> bool;
    /// Read a directory. Btrfs gives the names of this moment: one that comes later, also through a
    /// move of ours, is not among them.
    fn names(&self, directory: BorrowedFd<'_>) -> Result<Names>;
    /// Make a volume writable. Its owner can make it read-only, and nothing moves out of or into
    /// another place from a read-only volume.
    fn unlock(&self, volume: BorrowedFd<'_>) -> Result<()>;
    /// Move a whole volume.
    fn move_volume(&self, from: Place<'_>, to: Place<'_>) -> Result<()>;
    /// Write all earlier changes to the drive. Until then a power loss can bring back a deleted
    /// volume.
    fn commit(&self) -> Result<()>;
    /// Like `commit`, but false when the drive needs more than some seconds. It goes on with the
    /// write, and the next call waits for the same one.
    fn flush(&self) -> Result<bool>;
    /// Set the most bytes that the files of the volume may hold.
    fn limit(&self, volume: &Path, bytes: u64) -> Result<()>;
    /// The bytes that the volume holds, or `None` when the count is not reliable.
    fn used(&self, volume: &Path) -> Option<u64>;
    /// The bytes that no other volume holds, or `None` when the count is not reliable. The drive
    /// gets them back when the volume is deleted.
    fn alone(&self, volume: &Path) -> Option<u64>;
    /// The counts of many volumes at one moment. One with no reliable count is absent.
    fn counts(&self, volumes: Vec<PathBuf>) -> HashMap<PathBuf, Count>;
    fn number(&self, volume: &Path) -> Result<u64>;
    /// The numbers of the deleted volumes whose space the drive did not give back yet.
    fn clearing(&self) -> Result<Vec<u64>>;
    /// Whether a system unit of this name runs now. The name can be a pattern.
    fn runs(&self, units: &str) -> Result<bool>;
    /// Whether the drive counts what each volume holds right. Without that no limit is reliable.
    fn counts_right(&self) -> Result<bool>;
    /// Give the files account and its group a directory and each new file in it. `top` is the
    /// directory of the whole folder.
    fn share(&self, directory: &Path, top: bool) -> Result<()>;
    /// Let the files group pass through the directory above a volume, or only root.
    fn enclose(&self, directory: &Path, open: bool) -> Result<()>;
    fn space(&self) -> Result<Space>;
}
