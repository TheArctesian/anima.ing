//! A drive, opened for reading only.
//!
//! A file system that was not closed well repairs itself when it is opened, also for reading. So
//! the kernel sees the drive through a loop device that refuses each write. Then ext4, XFS and
//! Btrfs refuse to open a drive that needs a repair, and only then they get the option that leaves
//! the repair out: the newest files can be missing, and the person must know it.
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

use super::{Drive, device};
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
    format("ext2", "ext4", None, Some(("noload", None))),
    format("ext3", "ext4", None, Some(("noload", None))),
    format("ext4", "ext4", None, Some(("noload", None))),
    format(
        "xfs",
        "xfs",
        Some(("nouuid", None)),
        Some(("norecovery", None)),
    ),
    format(
        "btrfs",
        "btrfs",
        None,
        Some(("rescue", Some("nologreplay"))),
    ),
    format("vfat", "vfat", Some(("utf8", Some("1"))), None),
    format("exfat", "exfat", Some(("iocharset", Some("utf8"))), None),
    // It opens an unclean drive for reading and writes nothing; `is_unclean` asks for the mark.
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
            || is_unclean(format, device),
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

/// Open the drive as it is. When the kernel refuses because of the repair, open it without.
fn attach(
    format: &Format,
    mount: impl Fn(Option<Choice>) -> rustix::io::Result<OwnedFd>,
    is_unclean: impl Fn() -> bool,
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
        Ok(top) => Ok(attached(top, is_unclean())),
        // ext4 and XFS say that they cannot write. Btrfs gives the error of a bad drive, so only
        // the second try shows which of the two it was.
        Err(errno @ (Errno::ROFS | Errno::IO)) if format.unrepaired.is_some() => {
            let top = mount(format.unrepaired).map_err(|_| gone(errno))?;
            Ok(attached(top, true))
        }
        Err(errno) => Err(gone(errno)),
    }
}

/// Whether a drive that opened was not closed well. Windows leaves a mark, which only this file of
/// the kernel shows. Btrfs opens without a word when another use left the repair out. An answer that
/// cannot be read is a warning too.
fn is_unclean(format: &Format, device: &str) -> bool {
    match format.reader {
        "ntfs3" => {
            let device = device.trim_start_matches("/dev/");
            let shown = std::fs::read_to_string(format!("/proc/fs/ntfs3/{device}/volinfo"));
            shown.map_or(true, |text| says_dirty(&text))
        }
        "btrfs" => device::has_btrfs_log(device),
        _ => false,
    }
}

fn says_dirty(text: &str) -> bool {
    text.lines().any(|line| line.trim() == "dirty")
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
    fn tried(name: &str, mut errors: Vec<Errno>, dirty: bool) -> (Option<bool>, Vec<bool>) {
        errors.reverse();
        let (errors, tries) = (RefCell::new(errors), RefCell::new(Vec::new()));
        let mount = |option: Option<Choice>| {
            tries.borrow_mut().push(option.is_some());
            let error = errors.borrow_mut().pop();
            error.map_or_else(|| Ok(std::fs::File::open("/").unwrap().into()), Err)
        };
        let attached = attach(format(name), mount, || dirty);
        (attached.ok().map(|found| found.unclean), tries.into_inner())
    }

    #[test]
    fn the_repair_is_left_out_only_when_the_drive_needs_one() {
        assert_eq!(tried("ext4", vec![], false), (Some(false), vec![false]));
        for (name, errno) in [
            ("ext4", Errno::ROFS),
            ("xfs", Errno::ROFS),
            ("btrfs", Errno::IO),
        ] {
            let expected = (Some(true), vec![false, true]);
            assert_eq!(tried(name, vec![errno], false), expected, "{name}");
        }
        let broken = tried("btrfs", vec![Errno::IO, Errno::IO], false);
        assert_eq!(broken, (None, vec![false, true]));
        assert_eq!(
            tried("ext4", vec![Errno::INVAL], false),
            (None, vec![false])
        );
        assert_eq!(tried("vfat", vec![Errno::IO], false), (None, vec![false]));
        assert_eq!(tried("ntfs", vec![], true), (Some(true), vec![false]));
    }

    #[test]
    fn a_state_that_cannot_be_read_is_a_warning() {
        for (name, expected) in [("ntfs", true), ("btrfs", true), ("ext4", false)] {
            assert_eq!(is_unclean(format(name), "/dev/none"), expected, "{name}");
        }
    }

    #[test]
    fn a_format_says_whether_its_times_are_true_and_xfs_opens_twice() {
        let is_true = |name: &str| {
            let mount = |_| Ok(std::fs::File::open("/").unwrap().into());
            attach(format(name), mount, || false).unwrap().true_times
        };
        assert!(
            ["ext2", "ext3", "ext4", "xfs", "btrfs"]
                .into_iter()
                .all(is_true)
        );
        assert!(!["vfat", "exfat", "ntfs"].into_iter().any(is_true));
        assert_eq!(format("xfs").option, Some(("nouuid", None)));
    }

    #[test]
    fn the_mark_of_an_unclean_drive_is_read() {
        assert!(says_dirty("ntfs3.1\n4096\n10\n10\n5\ndirty\nclean\n"));
        assert!(!says_dirty("ntfs3.1\n4096\n10\n10\n5\nclean\nclean\n"));
    }
}
