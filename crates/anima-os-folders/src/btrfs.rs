//! The drive through the Btrfs and access-list programs.
use crate::{
    Error, FILES_ID, Result,
    reserve::Space,
    volumes::{Names, Place, Snapshot, Volumes, path_of},
};
use rustix::fs::{Dir, Stat, renameat};
use std::{
    ffi::{CStr, OsStr},
    fs::Permissions,
    io,
    os::fd::BorrowedFd,
    os::unix::fs::{PermissionsExt as _, chown},
    path::Path,
    process::{Command, Output, Stdio},
};

/// The inode number of the top of each volume. No other directory has it.
const VOLUME_TOP: u64 = 256;

/// Without this default list, a file that a person puts here would be read-only for applications.
const INSIDE: &str = "d:u::rwx,d:g::rwx,d:o::---";
/// Samba closes a share as root, without the right to pass the modes of files (`sharing.nix`), and
/// has to enter the folder for that. So root may enter it, but not list or change it. The default
/// list does not have this, so nothing below gets it. The mask keeps the rights of the group.
const TOP: &str = "u::rwx,u:0:--x,g::rwx,m::rwx,o::---,d:u::rwx,d:g::rwx,d:o::---";

pub struct Btrfs<'a> {
    pub root: &'a Path,
}

impl Volumes for Btrfs<'_> {
    fn create(&self, volume: &Path) -> Result<()> {
        btrfs("subvolume create", &[volume.as_os_str()])
    }

    fn snapshot(&self, from: &Path, to: &Path, kind: Snapshot) -> Result<()> {
        let mut arguments = vec![from.as_os_str(), to.as_os_str()];
        if kind == Snapshot::ReadOnly {
            arguments.insert(0, OsStr::new("-r"));
        }
        btrfs("subvolume snapshot", &arguments)
    }

    fn delete(&self, volume: &Path) -> Result<()> {
        btrfs("subvolume delete", &[volume.as_os_str()])
    }

    fn nested(&self, volume: &Path) -> Result<bool> {
        // Only whether there is a line counts: a name can hold a line break and imitate a line.
        let words = ["subvolume", "list", "-o"];
        let output = run("btrfs", words.map(OsStr::new).iter().copied(), volume)?;
        succeeded(&output, "subvolume list")?;
        Ok(!output.stdout.is_empty())
    }

    fn is_volume(&self, directory: &Stat) -> bool {
        directory.st_ino == VOLUME_TOP
    }

    fn names(&self, directory: BorrowedFd<'_>) -> Result<Names> {
        let entries = Dir::read_from(directory).map_err(io::Error::from)?;
        let names = entries.map(|entry| Ok(entry?.file_name().to_owned()));
        Ok(Box::new(names.filter(|name| {
            !matches!(name.as_deref().map(CStr::to_bytes), Ok(b"." | b".."))
        })))
    }

    fn unlock(&self, volume: BorrowedFd<'_>) -> Result<()> {
        let volume = path_of(volume);
        let words = ["property", "set", "-f", "-t", "subvol"].map(OsStr::new);
        let words = words
            .into_iter()
            .chain([volume.as_os_str(), OsStr::new("ro")]);
        let output = run("btrfs", words, Path::new("false"))?;
        succeeded(&output, "property set")
    }

    fn move_volume(&self, from: Place<'_>, to: Place<'_>) -> Result<()> {
        let moved = renameat(from.directory, from.name, to.directory, to.name);
        Ok(moved.map_err(io::Error::from)?)
    }

    fn commit(&self) -> Result<()> {
        btrfs("filesystem sync", &[self.root.as_os_str()])
    }

    fn limit(&self, volume: &Path, bytes: u64) -> Result<()> {
        let bytes = bytes.to_string();
        btrfs("qgroup limit", &[OsStr::new(&bytes), volume.as_os_str()])
    }

    fn used(&self, volume: &Path) -> Option<u64> {
        let words = ["--format", "json", "qgroup", "show", "-f"];
        let output = run("btrfs", words.map(OsStr::new).iter().copied(), volume).ok()?;
        referenced(&output)
    }

    fn counts_right(&self) -> Result<bool> {
        let words = ["qgroup", "show", "-f"];
        let output = run("btrfs", words.map(OsStr::new).iter().copied(), self.root)?;
        succeeded(&output, "qgroup show")?;
        Ok(!inconsistent(&output))
    }

    fn share(&self, directory: &Path, top: bool) -> Result<()> {
        chown(directory, Some(FILES_ID), Some(FILES_ID))?;
        std::fs::set_permissions(directory, Permissions::from_mode(0o2770))?;
        let words = ["--modify", if top { TOP } else { INSIDE }];
        let output = run("setfacl", words.map(OsStr::new).iter().copied(), directory)?;
        succeeded(&output, "setfacl")
    }

    fn enclose(&self, directory: &Path, open: bool) -> Result<()> {
        let (group, mode) = if open { (FILES_ID, 0o750) } else { (0, 0o700) };
        chown(directory, Some(0), Some(group))?;
        Ok(std::fs::set_permissions(
            directory,
            Permissions::from_mode(mode),
        )?)
    }

    fn space(&self) -> Result<Space> {
        let drive = rustix::fs::statvfs(self.root).map_err(std::io::Error::from)?;
        Ok(Space {
            total: drive.f_blocks.saturating_mul(drive.f_frsize),
            free: drive.f_bavail.saturating_mul(drive.f_frsize),
        })
    }
}

fn btrfs(action: &'static str, arguments: &[&OsStr]) -> Result<()> {
    let words = action.split(' ').map(OsStr::new);
    let Some((last, rest)) = arguments.split_last() else {
        return Err(Error::Storage(action));
    };
    let output = run("btrfs", words.chain(rest.iter().copied()), Path::new(last))?;
    succeeded(&output, action)
}

fn succeeded(output: &Output, action: &'static str) -> Result<()> {
    if output.status.success() {
        return Ok(());
    }
    eprintln!(
        "anima-os-folders: {action}: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Err(Error::Storage(action))
}

/// No path here can be read as an option: each starts at the folder root or in `/proc`, and holds
/// only identifiers of ours.
fn run<'a>(
    program: &str,
    words: impl Iterator<Item = &'a OsStr>,
    last: &Path,
) -> std::io::Result<Output> {
    Command::new("timeout")
        .args(["--kill-after=5", "120", program])
        .args(words)
        .arg(last)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .output()
}

/// The program only warns, and still shows the wrong counts.
fn inconsistent(output: &Output) -> bool {
    String::from_utf8_lossy(&output.stderr).contains("inconsistent")
}

fn referenced(output: &Output) -> Option<u64> {
    if inconsistent(output) || !output.status.success() {
        return None;
    }
    let table: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let mut groups = table["qgroup-show"].as_array()?.iter();
    // Level 0 groups are the subvolumes themselves.
    let own = groups.find(|group| {
        let id = group["qgroupid"].as_str();
        id.is_some_and(|id| id.starts_with("0/"))
    })?;
    own["referenced"].as_u64()
}

#[cfg(test)]
mod tests {
    use super::referenced;
    use std::{
        os::unix::process::ExitStatusExt as _,
        process::{ExitStatus, Output},
    };

    fn read(code: i32, warning: &str) -> Option<u64> {
        let table = r#"{"qgroup-show":[{"qgroupid":"1/0","referenced":9},
            {"qgroupid":"0/300","path":"folders/a/data","referenced":4096,"max_referenced":"none"}]}"#;
        referenced(&Output {
            status: ExitStatus::from_raw(code),
            stdout: table.into(),
            stderr: warning.into(),
        })
    }

    #[test]
    fn the_count_of_the_subvolume_is_read() {
        assert_eq!(read(0, ""), Some(4096));
    }

    #[test]
    fn an_unreliable_count_is_unknown() {
        assert_eq!(read(256, ""), None);
        assert_eq!(read(0, "WARNING: qgroup data inconsistent"), None);
    }
}
