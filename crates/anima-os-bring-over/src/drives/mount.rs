//! A drive, opened for reading only.
//!
//! A file system that was not closed well repairs itself when it is opened, also for reading. So
//! the kernel sees the drive through a loop device that refuses each write, and gets the option
//! that leaves the repair out.
use std::os::fd::OwnedFd;

use anima_os_disks::command::capture;
use rustix::mount::{
    FsMountFlags, FsOpenFlags, fsconfig_create, fsconfig_set_flag, fsconfig_set_string, fsmount,
    fsopen,
};

use super::Drive;
use crate::{Error, Result, server::mount::CLOSED};

struct Format {
    /// The name that `lsblk` gives.
    name: &'static str,
    /// The part of the kernel that reads it.
    reader: &'static str,
    options: &'static [(&'static str, Option<&'static str>)],
}

const FORMATS: [Format; 8] = [
    Format {
        name: "ext2",
        reader: "ext4",
        options: &[("noload", None)],
    },
    Format {
        name: "ext3",
        reader: "ext4",
        options: &[("noload", None)],
    },
    Format {
        name: "ext4",
        reader: "ext4",
        options: &[("noload", None)],
    },
    Format {
        name: "xfs",
        reader: "xfs",
        options: &[("norecovery", None)],
    },
    Format {
        name: "btrfs",
        reader: "btrfs",
        options: &[("rescue", Some("nologreplay"))],
    },
    Format {
        name: "vfat",
        reader: "vfat",
        options: &[("utf8", Some("1"))],
    },
    Format {
        name: "exfat",
        reader: "exfat",
        options: &[("iocharset", Some("utf8"))],
    },
    Format {
        name: "ntfs",
        reader: "ntfs3",
        options: &[("iocharset", Some("utf8"))],
    },
];

pub(super) fn known(name: &str) -> bool {
    FORMATS.iter().any(|format| format.name == name)
}

/// The top folder of the drive. The mount goes away when it is closed.
///
/// # Errors
/// The drive went away, or its files cannot be read.
pub fn open(drive: &Drive) -> Result<OwnedFd> {
    let name = drive.filesystem.as_deref().unwrap_or_default();
    let format = FORMATS.iter().find(|format| format.name == name);
    let format = format.ok_or(Error::NotFound("This server cannot read this format."))?;
    let words = ["--read-only", "--find", "--show", "--", &drive.device];
    let shown = capture("losetup", &words).map_err(|_| Error::SourceGone)?;
    let device = String::from_utf8_lossy(&shown).trim().to_owned();
    if !device.starts_with("/dev/loop") {
        return Err(Error::SourceGone);
    }
    let mounted = mount(&device, format).map_err(|error| {
        eprintln!("anima-os-bring-over: the drive cannot be opened: {error}");
        Error::SourceGone
    });
    // While the mount uses the device, this only marks it: it ends with the mount.
    if capture("losetup", &["--detach", &device]).is_err() {
        eprintln!("anima-os-bring-over: the loop device stays until the next restart");
    }
    mounted
}

fn mount(device: &str, format: &Format) -> rustix::io::Result<OwnedFd> {
    let context = fsopen(format.reader, FsOpenFlags::FSOPEN_CLOEXEC)?;
    fsconfig_set_string(&context, "source", device)?;
    fsconfig_set_flag(&context, "ro")?;
    for (key, value) in format.options {
        match value {
            Some(value) => fsconfig_set_string(&context, *key, *value)?,
            None => fsconfig_set_flag(&context, *key)?,
        }
    }
    fsconfig_create(&context)?;
    fsmount(&context, FsMountFlags::FSMOUNT_CLOEXEC, CLOSED)
}
