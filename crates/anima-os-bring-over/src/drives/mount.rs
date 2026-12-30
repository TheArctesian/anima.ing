//! A drive, opened for reading only.
//!
//! A file system that was not closed well repairs itself when it is opened, also for reading. So
//! the kernel sees the drive through a loop device that refuses each write. Then ext4, XFS and
//! Btrfs refuse to open a drive that needs a repair. Without it, ext4 and XFS can show folders that
//! do not fit together, so their drive must be closed first. Btrfs still has all as it was at one
//! moment, so it opens without the repair: only the newest files can be missing, and the person must
//! know it.
//!
//! A drive can be open twice, for example for a look into it during a copy. XFS allows that with an
//! option. Btrfs knows a drive by its identifier and refuses a second device with the same one, so
//! both uses then share one loop device.
use std::{
    os::fd::OwnedFd,
    path::Path,
    process::{Command, Stdio},
};

use rustix::{
    io::Errno,
    mount::{
        FsMountFlags, FsOpenFlags, fsconfig_create, fsconfig_set_flag, fsconfig_set_string,
        fsmount, fsopen,
    },
};

use super::{Drive, device, marks};
use crate::{Error, Result, host::Attached, server::mount::CLOSED};

type Choice = (&'static str, Option<&'static str>);

struct Format {
    /// The name that `lsblk` gives.
    name: &'static str,
    /// The part of the kernel that reads it.
    reader: &'static str,
    option: Option<Choice>,
    /// Open a drive that needs a repair, without the repair.
    unrepaired: Option<Choice>,
}

const fn format(
    name: &'static str,
    reader: &'static str,
    option: Option<Choice>,
    unrepaired: Option<Choice>,
) -> Format {
    Format {
        name,
        reader,
        option,
        unrepaired,
    }
}

const FORMATS: [Format; 8] = [
    format("ext2", "ext4", None, None),
    format("ext3", "ext4", None, None),
    format("ext4", "ext4", None, None),
    format("xfs", "xfs", Some(("nouuid", None)), None),
    format(
        "btrfs",
        "btrfs",
        None,
        Some(("rescue", Some("nologreplay"))),
    ),
    format("vfat", "vfat", Some(("utf8", Some("1"))), None),
    format("exfat", "exfat", Some(("iocharset", Some("utf8"))), None),
    format("ntfs", "ntfs3", Some(("iocharset", Some("utf8"))), None),
];

pub(super) fn known(name: &str) -> bool {
    FORMATS.iter().any(|format| format.name == name)
}

/// These keep the time of the last change by themselves. FAT and exFAT have no such time, and on NTFS
/// a program of Windows can set it.
fn has_true_times(name: &str) -> bool {
    ["ext2", "ext3", "ext4", "xfs", "btrfs"].contains(&name)
}

/// The top folder of the drive. The mount goes away when it is closed.
///
/// # Errors
/// The drive went away, or its files cannot be read.
pub fn open(drive: &Drive) -> Result<Attached> {
    let name = drive.filesystem.as_deref().unwrap_or_default();
    let format = FORMATS.iter().find(|format| format.name == name);
    let format = format.ok_or(Error::NotFound("This server cannot read this format."))?;
    let attach_at = |device: &str| {
        attach(
            format,
            |option| mount(device, format, option),
            |top| marks::is_unclean(format.name, device, top),
        )
    };
    let finish = |attached: Attached| Attached {
        device: Some(drive.device.clone()),
        ..attached
    };
    // It can go away at this moment. Then the drive gets a new one.
    if format.name == "btrfs"
        && let Some(shared) = device::loop_of(Path::new("/sys/block"), &drive.device)
        && let Ok(attached) = attach_at(&shared)
    {
        return Ok(finish(attached));
    }
    let shown = losetup(&["--read-only", "--find", "--show", "--", &drive.device])?;
    let device = shown.trim();
    if !device.starts_with("/dev/loop") {
        return Err(Error::SourceGone);
    }
    let attached = attach_at(device);
    // While the mount uses the device, this only marks it: it ends with the mount.
    if losetup(&["--detach", device]).is_err() {
        eprintln!("anima-os-bring-over: the loop device stays until the next restart");
    }
    attached.map(finish)
}

/// Its messages can name a drive, so they go nowhere.
fn losetup(words: &[&str]) -> Result<String> {
    let output = Command::new("timeout")
        .args(["--kill-after=5", "30", "losetup"])
        .args(words)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let output = output.map_err(|_| Error::SourceGone)?;
    if !output.status.success() {
        return Err(Error::SourceGone);
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Open the drive as it is. When the kernel refuses because of the repair, open it without, or say
/// that the drive must be closed first.
fn attach(
    format: &Format,
    mount: impl Fn(Option<Choice>) -> rustix::io::Result<OwnedFd>,
    is_unclean: impl Fn(&OwnedFd) -> bool,
) -> Result<Attached> {
    let gone = |errno: Errno| {
        eprintln!("anima-os-bring-over: a drive cannot be opened: {errno}");
        Error::SourceGone
    };
    let attached = |top, unclean| Attached {
        top,
        unclean,
        true_times: has_true_times(format.name),
        device: None,
    };
    match mount(None) {
        Ok(top) => {
            let unclean = is_unclean(&top);
            Ok(attached(top, unclean))
        }
        // Btrfs gives the error of a bad drive, so only the second try shows which of the two it
        // was.
        Err(errno @ (Errno::ROFS | Errno::IO)) if format.unrepaired.is_some() => {
            let top = mount(format.unrepaired).map_err(|_| gone(errno))?;
            Ok(attached(top, true))
        }
        Err(Errno::ROFS) => Err(Error::NotClosedWell),
        Err(errno) => Err(gone(errno)),
    }
}

fn mount(device: &str, format: &Format, unrepaired: Option<Choice>) -> rustix::io::Result<OwnedFd> {
    let context = fsopen(format.reader, FsOpenFlags::FSOPEN_CLOEXEC)?;
    fsconfig_set_string(&context, "source", device)?;
    fsconfig_set_flag(&context, "ro")?;
    for (key, value) in format.option.iter().chain(&unrepaired) {
        match value {
            Some(value) => fsconfig_set_string(&context, *key, *value)?,
            None => fsconfig_set_flag(&context, *key)?,
        }
    }
    fsconfig_create(&context)?;
    fsmount(&context, FsMountFlags::FSMOUNT_CLOEXEC, CLOSED)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn format(name: &str) -> &'static Format {
        FORMATS.iter().find(|format| format.name == name).unwrap()
    }

    /// A kernel that gives these errors one after the other, and then opens the drive.
    fn tried(name: &str, mut errors: Vec<Errno>, dirty: bool) -> (Result<bool>, Vec<bool>) {
        errors.reverse();
        let (errors, tries) = (RefCell::new(errors), RefCell::new(Vec::new()));
        let mount = |option: Option<Choice>| {
            tries.borrow_mut().push(option.is_some());
            let error = errors.borrow_mut().pop();
            error.map_or_else(|| Ok(std::fs::File::open("/").unwrap().into()), Err)
        };
        let attached = attach(format(name), mount, |_| dirty);
        (attached.map(|found| found.unclean), tries.into_inner())
    }

    #[test]
    fn a_drive_that_needs_a_repair_must_be_closed_first() {
        for name in ["ext3", "ext4", "xfs"] {
            let refused = (Err(Error::NotClosedWell), vec![false]);
            assert_eq!(tried(name, vec![Errno::ROFS], false), refused, "{name}");
        }
    }

    #[test]
    fn only_btrfs_opens_without_its_repair() {
        let opened = (Ok(true), vec![false, true]);
        assert_eq!(tried("btrfs", vec![Errno::IO], false), opened);
        assert_eq!(tried("btrfs", vec![Errno::ROFS], false), opened);
        let broken = (Err(Error::SourceGone), vec![false, true]);
        assert_eq!(tried("btrfs", vec![Errno::IO, Errno::IO], false), broken);
    }

    #[test]
    fn a_drive_that_opens_says_how_it_was_closed_and_a_bad_one_does_not_open() {
        for name in ["ext4", "xfs", "ntfs", "vfat"] {
            assert_eq!(tried(name, vec![], false), (Ok(false), vec![false]));
            assert_eq!(tried(name, vec![], true), (Ok(true), vec![false]));
            let bad = (Err(Error::SourceGone), vec![false]);
            assert_eq!(tried(name, vec![Errno::IO], false), bad);
        }
    }

    #[test]
    fn a_format_says_whether_its_times_are_true_and_xfs_opens_twice() {
        let is_true = |name: &str| {
            let mount = |_| Ok(std::fs::File::open("/").unwrap().into());
            attach(format(name), mount, |_| false).unwrap().true_times
        };
        assert!(
            ["ext2", "ext3", "ext4", "xfs", "btrfs"]
                .into_iter()
                .all(is_true)
        );
        assert!(!["vfat", "exfat", "ntfs"].into_iter().any(is_true));
        assert_eq!(format("xfs").option, Some(("nouuid", None)));
    }
}
