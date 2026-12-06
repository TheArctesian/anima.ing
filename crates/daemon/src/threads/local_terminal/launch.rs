//! Open the PTY, then verify the worktree identity again in its session leader.

use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt as _;
use std::path::{Component, Path};
use std::process::{Command, ExitCode, Stdio};
use tokio::process::{Child, Command as TokioCommand};

use super::FolderId;

pub(super) const READY: [u8; 6] = *b"ready\n";

use rustix::fs::{Mode, OFlags};
use rustix::termios::Winsize;

pub(super) fn open(
    (folder, identity): (&Path, FolderId),
    size: (u16, u16),
    env: &[(String, String)],
    script: bool,
) -> io::Result<(Child, OwnedFd)> {
    let (device, number) = identity.coordinates();
    let _directory = verified(folder, device, number)?;
    let master = rustix::fs::open(
        "/dev/ptmx",
        OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )?;
    rustix::pty::grantpt(&master)?;
    rustix::pty::unlockpt(&master)?;
    let slave = rustix::pty::ptsname(&master, Vec::new())?;
    let slave = slave.to_str().map_err(io::Error::other)?;
    let mut child = TokioCommand::new(std::env::current_exe()?);
    child
        .kill_on_drop(true)
        .arg("local-terminal-helper")
        .arg(folder)
        .arg(device.to_string())
        .arg(number.to_string())
        .arg(slave)
        .arg(size.0.to_string())
        .arg(size.1.to_string())
        .env_clear()
        .envs(
            env.iter()
                .filter(|(name, _)| environment(name))
                .map(|(key, value)| (key, value)),
        )
        .env("TERM", "xterm-256color")
        .stdin(if script {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if script {
        child.arg("script");
    }
    Ok((child.spawn()?, master))
}

fn environment(name: &str) -> bool {
    matches!(
        name,
        "HOME" | "USER" | "LOGNAME" | "PATH" | "LANG" | "LC_ALL" | "LC_CTYPE" | "SHELL"
    )
}

pub(super) fn size_terminal(master: &OwnedFd, (rows, cols): (u16, u16)) -> io::Result<()> {
    let size = Winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    Ok(rustix::termios::tcsetwinsize(master, size)?)
}

fn verified(folder: &Path, device: u64, number: u64) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let mut parts = folder.components();
    if parts.next() != Some(Component::RootDir) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut at = rustix::fs::open("/", flags, Mode::empty())?;
    for part in parts {
        let Component::Normal(name) = part else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        at = rustix::fs::openat(&at, name, flags, Mode::empty())?;
    }
    let at = File::from(at);
    let metadata = at.metadata()?;
    if (metadata.dev(), metadata.ino()) != (device, number) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(at)
}

/// The private PTY helper runs with the caller's own rights and nothing from the daemon login.
pub fn helper(args: &[String]) -> ExitCode {
    match start_shell(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn start_shell(args: &[String]) -> io::Result<()> {
    let [folder, device, inode, slave, rows, cols, command @ ..] = args else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    let numbers = |value: &str| value.parse::<u64>().map_err(io::Error::other);
    let dimensions = |value: &str| value.parse::<u16>().map_err(io::Error::other);
    let source = match command {
        [] => None,
        [mode] if mode == "script" => {
            let descriptor = rustix::io::dup(rustix::stdio::stdin())?;
            rustix::io::fcntl_setfd(&descriptor, rustix::io::FdFlags::empty())?;
            Some(descriptor)
        }
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    let directory = verified(Path::new(folder), numbers(device)?, numbers(inode)?)?;
    if !Path::new(slave).starts_with("/dev") {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    rustix::process::fchdir(&directory)?;
    rustix::process::setsid()?;
    let slave = rustix::fs::open(
        slave.as_str(),
        OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    size_terminal(&slave, (dimensions(rows)?, dimensions(cols)?))?;
    rustix::termios::tcsetpgrp(&slave, rustix::process::getpgrp())?;
    std::io::stdout().write_all(&READY)?;
    std::io::stdout().flush()?;
    rustix::stdio::dup2_stdin(&slave)?;
    rustix::stdio::dup2_stdout(&slave)?;
    rustix::stdio::dup2_stderr(&slave)?;
    let shell = std::env::var_os("SHELL").filter(|shell| Path::new(shell).is_absolute());
    let program = shell
        .as_deref()
        .unwrap_or_else(|| std::ffi::OsStr::new("/bin/sh"));
    let mut shell = Command::new(program);
    if let Some(descriptor) = &source {
        shell.arg(format!("/dev/fd/{}", descriptor.as_raw_fd()));
    } else {
        shell.arg("-i");
    }
    Err(shell.exec())
}
