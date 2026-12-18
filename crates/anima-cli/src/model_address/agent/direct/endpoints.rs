//! Same-user loopback ports for desktop Chat and the local Code runner.
use super::custom::{configured, environment};
use crate::{environment::process_config_dir, model_address::inventory, private_file};
use rustix::fs::{Mode, OFlags, open};
use serde::{Deserialize, Serialize};
use std::fs::{DirBuilder, File};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;

const FILE: &str = "ports";

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error(
        "Check ownership and permissions of the local-models configuration folder and its ports file."
    )]
    Storage,
    #[error(
        "Use a distinct port from 1024 to 65535, excluding 1234 and 11434. Up to eight ports can be saved."
    )]
    Port,
    #[error("Confirm that you trust this local server first.")]
    Consent,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Read,
    Add { port: u16, confirmed: bool },
    Remove { port: u16 },
}

#[derive(Serialize, Debug)]
pub struct Ports {
    saved: Vec<u16>,
    environment: Vec<u16>,
}

fn saved(folder: &Path) -> Result<Vec<u16>, Failure> {
    let flags = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::RDONLY | OFlags::DIRECTORY;
    let dir = match open(folder, flags, Mode::empty()) {
        Ok(fd) => File::from(fd),
        Err(rustix::io::Errno::NOENT) => return Ok(Vec::new()),
        Err(_) => return Err(Failure::Storage),
    };
    inventory::private(&dir, 0o700, true).map_err(|_| Failure::Storage)?;
    if matches!(folder.join(FILE).symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
    {
        return Ok(Vec::new());
    }
    let bytes = inventory::private_bytes(folder, FILE).map_err(|_| Failure::Storage)?;
    let value = std::str::from_utf8(&bytes).map_err(|_| Failure::Storage)?;
    configured(value).ok_or(Failure::Storage)
}

fn apply(folder: &Path, environment: Vec<u16>, request: Request) -> Result<Ports, Failure> {
    let mut saved = saved(folder)?;
    match request {
        Request::Read => return Ok(Ports { saved, environment }),
        Request::Add {
            confirmed: false, ..
        } => return Err(Failure::Consent),
        Request::Add { port, .. } => {
            if environment.contains(&port) {
                return Err(Failure::Port);
            }
            saved.push(port);
        }
        Request::Remove { port } => {
            if !saved.contains(&port) {
                return Err(Failure::Port);
            }
            saved.retain(|p| *p != port);
        }
    }
    if saved.is_empty() {
        private_file::remove(&folder.join(FILE)).map_err(|_| Failure::Storage)?;
    } else {
        let text = saved
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        configured(&text).ok_or(Failure::Port)?;
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)
            .map_err(|_| Failure::Storage)?;
        private_file::write(folder, FILE, text.as_bytes()).map_err(|_| Failure::Storage)?;
    }
    Ok(Ports {
        saved: self::saved(folder)?,
        environment,
    })
}

/// Read or change this OS user's trusted ports. No connection is opened.
///
/// # Errors
/// Refuses invalid ports, unconfirmed additions and unsafe or unreadable storage.
pub fn settings(request: Request) -> Result<Ports, Failure> {
    let folder = process_config_dir()
        .filter(|p| p.is_absolute())
        .ok_or(Failure::Storage)?
        .join("local-models");
    apply(&folder, environment(), request)
}

pub(super) fn ports() -> Vec<u16> {
    let Ok(mut ports) = settings(Request::Read) else {
        // Environment consent is independent. Never use a stale saved list.
        return environment();
    };
    ports.saved.extend(ports.environment);
    ports.saved.sort_unstable();
    ports.saved.dedup();
    ports.saved
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    #[test]
    fn local_agent_endpoint_consent_is_per_port_and_revocable() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("local-models");
        let run = |request| apply(&folder, vec![9090], request);
        let add = |port| Request::Add {
            port,
            confirmed: true,
        };
        assert!(
            run(Request::Add {
                port: 8080,
                confirmed: false
            })
            .is_err()
        );
        for port in [80, 1234, 11434, 9090] {
            assert!(run(add(port)).is_err());
        }
        assert!(!folder.exists());
        run(add(8080)).unwrap();
        assert!(run(add(8080)).is_err());
        let read = run(Request::Read).unwrap();
        assert_eq!(read.saved, [8080]);
        assert_eq!(read.environment, [9090]);
        run(Request::Remove { port: 8080 }).unwrap();
        assert!(run(Request::Read).unwrap().saved.is_empty());
    }

    #[test]
    fn local_agent_endpoint_refuses_exposure_symlinks_and_invalid_lists() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("local-models");
        private_file::write(&folder, FILE, b"8080,http://example.org").unwrap();
        assert!(saved(&folder).is_err());
        private_file::write(&folder, FILE, b"8080").unwrap();
        std::fs::set_permissions(folder.join(FILE), std::fs::Permissions::from_mode(0o644))
            .unwrap();
        assert!(saved(&folder).is_err());
        private_file::write(&folder, "other", b"8080").unwrap();
        private_file::remove(&folder.join(FILE)).unwrap();
        symlink("other", folder.join(FILE)).unwrap();
        assert!(saved(&folder).is_err());
    }
}
