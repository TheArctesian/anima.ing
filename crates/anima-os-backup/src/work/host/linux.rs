//! Drives and mounts through the programs of util-linux. The program runs in a mount space of its
//! own (its package starts it so), so each mount goes away with it, also after a crash.
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use super::{
    FoundDrive, Host, Space,
    drives::{self, FORMATS},
};
use crate::{
    answer::Access,
    failure::{Failure, Reason},
};

const COLUMNS: &str = "TYPE,TRAN,MODEL,SIZE,FSTYPE,LABEL,UUID,PARTTYPE,MOUNTPOINTS";
const CLOSED: &str = "nosuid,nodev,noexec,nosymfollow";

#[derive(Debug, Clone, Copy)]
pub struct Linux;

impl Host for Linux {
    fn drives(&self) -> Result<Vec<FoundDrive>, Failure> {
        const UNREAD: Failure = Failure::internal("The list of drives cannot be read.");
        let output = run("lsblk", &["--json", "--bytes", "--output", COLUMNS], &[])
            .filter(|output| output.status.success())
            .ok_or(UNREAD)?;
        drives::read(&output.stdout).ok_or(UNREAD)
    }

    fn present(&self, file_system: &str) -> bool {
        device(file_system).is_some_and(|device| device.exists())
    }

    fn mount(&self, file_system: &str, at: &Path, access: Access) -> Result<(), Failure> {
        let device = device(file_system)
            .filter(|device| device.exists())
            .ok_or(Reason::TargetAway)?;
        let access = match access {
            Access::ReadWrite => "rw",
            Access::ReadOnly => "ro",
        };
        let options = format!("{access},{CLOSED}");
        let words = ["--types", &FORMATS.join(","), "--options", &options, "--"];
        let paths = [device.as_os_str(), at.as_os_str()];
        done(run("mount", &words, &paths), "The drive cannot be opened.")
    }

    fn show(&self, from: &Path, at: &Path) -> Result<(), Failure> {
        const FAILED: &str = "The files to copy cannot be opened.";
        let paths = [from.as_os_str(), at.as_os_str()];
        done(run("mount", &["--bind", "--"], &paths), FAILED)?;
        let options = "remount,bind,ro,nosuid,nodev,noexec";
        let closed = run("mount", &["--options", options, "--"], &[at.as_os_str()]);
        done(closed, FAILED).inspect_err(|_| {
            // The mount goes away with the program too.
            let _ = self.unmount(at);
        })
    }

    fn unmount(&self, at: &Path) -> Result<(), Failure> {
        let ended = run("umount", &["--"], &[at.as_os_str()]);
        done(ended, "The drive is still in use.")
    }

    fn space(&self, folder: &Path) -> Result<Space, Failure> {
        let found = rustix::fs::statvfs(folder)
            .map_err(|_| Failure::internal("The free space cannot be read."))?;
        Ok(Space {
            free: found.f_bavail.saturating_mul(found.f_frsize),
            total: found.f_blocks.saturating_mul(found.f_frsize),
        })
    }

    fn apps(&self) -> Option<Vec<String>> {
        let project = r#"{{.Label "com.docker.compose.project"}}"#;
        let listed = run("docker", &["ps", "--all", "--format", project], &[])?;
        if !listed.status.success() {
            return None;
        }
        let text = String::from_utf8(listed.stdout).ok()?;
        let mut names: Vec<_> = text
            .lines()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect();
        names.sort();
        names.dedup();
        Some(names)
    }
}

/// The identifiers of file systems hold only letters, digits and hyphens.
fn device(file_system: &str) -> Option<PathBuf> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    let named = !file_system.is_empty() && file_system.bytes().all(plain);
    named.then(|| Path::new("/dev/disk/by-uuid").join(file_system))
}

fn run(program: &str, words: &[&str], paths: &[&OsStr]) -> Option<Output> {
    // An unmount first writes everything that waits, which takes long on a slow drive.
    let limit = if program == "umount" { "900" } else { "60" };
    let words = words.iter().map(OsString::from);
    Command::new("timeout")
        .args(["--kill-after=5", limit, program])
        .args(words)
        .args(paths)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .output()
        .ok()
}

fn done(output: Option<Output>, message: &'static str) -> Result<(), Failure> {
    match output {
        Some(output) if output.status.success() => Ok(()),
        _ => Err(Failure::internal(message)),
    }
}
