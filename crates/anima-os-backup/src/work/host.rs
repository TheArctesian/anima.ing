//! What the copies need from the operating system: drives, mounts, free space and shared folders.
mod drives;
mod linux;
mod people;
mod shared;

use std::path::Path;

use crate::{answer::Access, failure::Failure};
pub use drives::FoundDrive;
pub use linux::Linux;
pub use people::{People, SharingProgram};
pub(super) use shared::move_contents;
pub use shared::{FoldersProgram, Point, Shared, SharedFolder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub free: u64,
    pub total: u64,
}

pub trait Host: Sync {
    /// The USB drives that are plugged in.
    ///
    /// # Errors
    /// The list cannot be read.
    fn drives(&self) -> Result<Vec<FoundDrive>, Failure>;

    /// Whether the drive with this file system is plugged in. It does not touch the drive.
    fn present(&self, file_system: &str) -> bool;

    /// Mounts a drive at the empty folder `at`. No file on it can act as a program, a device or a
    /// link.
    ///
    /// # Errors
    /// The drive is away, or it cannot be mounted.
    fn mount(&self, file_system: &str, at: &Path, access: Access) -> Result<(), Failure>;

    /// Shows the folder `from` at the empty folder `at`, for reading only.
    ///
    /// # Errors
    /// The folder cannot be shown.
    fn show(&self, from: &Path, at: &Path) -> Result<(), Failure>;

    /// # Errors
    /// Something still uses the mount.
    fn unmount(&self, at: &Path) -> Result<(), Failure>;

    /// # Errors
    /// The space cannot be read.
    fn space(&self, folder: &Path) -> Result<Space, Failure>;

    /// The names of the applications, or `None` when they cannot be listed.
    fn apps(&self) -> Option<Vec<String>>;
}
