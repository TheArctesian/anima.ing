//! What the machine has before "Manage applications" goes on: its Docker, and the right of the user
//! to it.

use std::io;
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use super::docker::{self, Packages};
use super::offer::{Asker, Error};
use super::{DOCKER, ENGINE_SOCKET, Programs, programs};
use crate::units::step::Step;

/// The Docker of the system.
pub enum Docker {
    Runs,
    /// The programs are installed and the engine does not run.
    Stopped,
    /// Whether the system already gets packages from the repository of Docker.
    Missing(Packages, bool),
}

impl Docker {
    pub const fn next_boot(&self) -> bool {
        matches!(self, Self::Missing(Packages::Bazzite, _))
    }

    pub fn steps(&self) -> Vec<Step> {
        match self {
            Self::Runs => Vec::new(),
            Self::Stopped => vec![docker::start_step()],
            Self::Missing(packages, has_source) => packages.install_steps(*has_source),
        }
    }
}

pub fn docker_of() -> Result<(Programs, Docker), Error> {
    let runs = is_system_engine(Path::new(ENGINE_SOCKET));
    if let Some(found) = programs(exists) {
        if runs {
            return Ok((found, Docker::Runs));
        }
        // A rootless Docker has the programs and no unit of the system.
        return if DOCKER_UNITS.iter().any(|unit| exists(unit)) {
            Ok((found, Docker::Stopped))
        } else {
            Err(Error::NoSystemEngine)
        };
    }
    if runs || DOCKER.iter().any(|path| exists(path)) {
        return Err(Error::NoDockerPrograms);
    }
    let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    Packages::of(&os_release, exists("/run/ostree-booted"))
        .map(|packages| {
            (
                packages.programs(),
                Docker::Missing(packages, docker::has_source(&apt_sources())),
            )
        })
        .ok_or(Error::NoDockerPrograms)
}

const DOCKER_UNITS: [&str; 2] = [
    "/usr/lib/systemd/system/docker.service",
    "/etc/systemd/system/docker.service",
];

/// The text of each source file of apt that this user can read.
fn apt_sources() -> Vec<String> {
    let folder = std::fs::read_dir("/etc/apt/sources.list.d").into_iter();
    let files = folder.flatten().flatten().map(|entry| entry.path());
    files
        .filter(|path| {
            path.extension()
                .is_some_and(|kind| kind == "list" || kind == "sources")
        })
        .chain([PathBuf::from("/etc/apt/sources.list")])
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .collect()
}

pub fn exists(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// The real socket of the engine is a socket that root owns (Section 4.1: a system engine).
fn is_system_engine(path: &Path) -> bool {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    std::fs::metadata(real).is_ok_and(|found| found.file_type().is_socket() && found.uid() == 0)
}

/// Whether the user `uid` can use Docker directly (R-226). Root reads it from the groups of the
/// user, because its own right to the socket says nothing of the user.
pub fn has_docker_right(asker: Asker, uid: u32) -> Result<bool, Error> {
    if asker != Asker::Root && can_write(ENGINE_SOCKET) {
        return Ok(true);
    }
    let failed = |error: nix::Error| Error::Program(error.into());
    let user = nix::unistd::User::from_uid(uid.into())
        .map_err(failed)?
        .ok_or_else(|| Error::Program(io::ErrorKind::NotFound.into()))?;
    let Some(docker) = nix::unistd::Group::from_name("docker").map_err(failed)? else {
        return Ok(false);
    };
    let name = std::ffi::CString::new(user.name)
        .map_err(|_| Error::Program(io::ErrorKind::InvalidData.into()))?;
    let groups = nix::unistd::getgrouplist(&name, user.gid).map_err(failed)?;
    Ok(groups.contains(&docker.gid))
}

/// This process can write the socket: the same right that the startup check refuses.
fn can_write(path: &str) -> bool {
    rustix::fs::access(path, rustix::fs::Access::WRITE_OK).is_ok()
}
