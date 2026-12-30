//! The copy itself, from one open directory to another. It knows no drives and no servers.
//!
//! Each step goes from an open directory to one name in it, never through a link, so that neither
//! side can lead the copy to another place while it runs.
pub mod again;
pub mod copying;
mod finished;
pub mod names;
pub mod skips;
pub mod staging;
pub mod survey;
pub mod walk;

use std::os::fd::{AsFd, OwnedFd};

use rustix::fs::{Mode, OFlags, ResolveFlags, openat2};
use serde::{Deserialize, Serialize};

pub use finished::{Finished, Sum};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amount {
    pub files: u64,
    pub bytes: u64,
}

impl Amount {
    pub(crate) fn add(&mut self, bytes: u64) {
        self.files += 1;
        self.bytes = self.bytes.saturating_add(bytes);
    }
}

/// The owner and the modes of what is copied. They are those of the shared folder.
#[derive(Clone, Copy, Debug)]
pub struct Access {
    pub owner: u32,
    pub group: u32,
    pub folder_mode: u32,
    pub file_mode: u32,
}

impl Access {
    pub const SHARED: Self = Self {
        owner: crate::FILES_ID,
        group: crate::FILES_ID,
        folder_mode: 0o2770,
        file_mode: 0o660,
    };
}

/// Called often during the work. An error stops it at the next safe place.
pub type Pulse<'a> = dyn FnMut(Amount) -> crate::Result<()> + 'a;

const INSIDE: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_MAGICLINKS)
    .union(ResolveFlags::NO_XDEV);

/// Open a directory below `above`. No link and no mount can lead elsewhere.
///
/// # Errors
/// It is absent, is not a directory, or a part of the path is a link or a mount.
pub fn folder(above: impl AsFd, path: impl rustix::path::Arg) -> rustix::io::Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    openat2(above, path, flags, Mode::empty(), INSIDE)
}

/// Open a file or a folder below `above`, with the same rules.
pub(crate) fn any(above: impl AsFd, path: &str) -> rustix::io::Result<OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    openat2(above, path, flags, Mode::empty(), INSIDE)
}

/// Open one file for reading. A pipe in its place cannot stop the program.
fn file(above: impl AsFd, name: &std::ffi::CStr) -> rustix::io::Result<OwnedFd> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    openat2(above, name, flags, Mode::empty(), INSIDE)
}
