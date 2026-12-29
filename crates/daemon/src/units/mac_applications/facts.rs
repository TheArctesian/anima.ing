//! What the Mac has before "Manage applications" goes on: the Docker engine of the user, and a
//! session at the screen where Docker Desktop can start.

use std::fs;
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::Path;
use std::process::{Command, Stdio};

use super::offer::Error;
use super::{DOCKER, Engine, LAUNCHCTL, docker, engine, has_other_engine};
use crate::units::step::Step;

/// The engine of the user, the commands that install and start it, and whether they install it.
///
/// # Errors
/// [`Error::NoSession`] when Docker Desktop must start and nobody is logged in at the screen: it
/// starts only there, so nothing is downloaded before that is so.
pub fn docker_steps(
    (name, uid): (&str, u32),
    home: &Path,
) -> Result<(Engine, Vec<Step>, bool), Error> {
    let found = docker_of(home, uid)?;
    if !matches!(found, Docker::Runs(_)) && !has_session(uid) {
        return Err(Error::NoSession);
    }
    let mut steps = Vec::new();
    let installs = matches!(found, Docker::Missing);
    let found = match found {
        Docker::Runs(found) => found,
        Docker::Stopped | Docker::Missing => docker::desktop(home),
    };
    if installs {
        steps = docker::install_steps(docker::address(apple_silicon()), name);
    }
    if !is_engine_of(&found.socket, uid) {
        steps.extend(docker::start_steps(&found, uid));
    }
    Ok((found, steps, installs))
}

/// The Docker of the user.
enum Docker {
    Runs(Engine),
    /// Docker Desktop is installed and does not run.
    Stopped,
    Missing,
}

fn docker_of(home: &Path, uid: u32) -> Result<Docker, Error> {
    let exists = |path: &str| Path::new(path).is_file();
    if let Some(found) = engine(home, |socket| is_engine_of(socket, uid), exists) {
        return Ok(Docker::Runs(found));
    }
    let is_there = |path: &Path| fs::symlink_metadata(path).is_ok();
    if has_other_engine(home, is_there) {
        return Err(Error::NoEngine);
    }
    if Path::new(docker::APPLICATION).is_dir() {
        return Ok(Docker::Stopped);
    }
    if engine(home, |_| true, exists).is_some() {
        return Err(Error::NoEngine);
    }
    if DOCKER.iter().any(|path| exists(path)) {
        return Err(Error::NoDockerPrograms);
    }
    Ok(Docker::Missing)
}

/// Whether the processor is of Apple, also when this program runs translated.
fn apple_silicon() -> bool {
    Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.optional.arm64"])
        .env_clear()
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|answer| answer.stdout.starts_with(b"1"))
}

/// The real socket is a socket of the user `uid`: an engine of a user (Section 6.4.1).
fn is_engine_of(socket: &Path, uid: u32) -> bool {
    fs::canonicalize(socket)
        .and_then(fs::metadata)
        .is_ok_and(|found| found.file_type().is_socket() && found.uid() == uid)
}

/// Whether the user `uid` is logged in at the screen: launchd has a domain for that session only.
fn has_session(uid: u32) -> bool {
    Command::new(LAUNCHCTL)
        .args(["print", &format!("gui/{uid}")])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
