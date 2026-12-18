//! Same-user loopback ports for desktop Chat and the local Code runner.
use super::custom::{configured, environment};
use crate::{environment::process_config_dir, model_address::inventory, private_file};
use rustix::fs::{Mode, OFlags, open};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::Path;
use uuid::Uuid;
use zeroize::Zeroizing;
mod credential;
type Saved = Vec<(u16, Option<Uuid>)>;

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
    #[error("Enter a key of up to 4096 printable ASCII characters without spaces.")]
    InvalidKey,
    #[error("Unlock the operating system key store and try again.")]
    Keyring,
    #[error(
        "The port is no longer trusted. Remove its remaining ing.anima.local-model entry in your operating system key store."
    )]
    Cleanup,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Read,
    Add {
        port: u16,
        confirmed: bool,
        key: Option<Zeroizing<String>>,
    },
    Remove {
        port: u16,
    },
}

#[derive(Serialize, Debug)]
pub struct Ports {
    saved: Vec<u16>,
    environment: Vec<u16>,
    authenticated: Vec<u16>,
}

fn saved(folder: &Path) -> Result<Saved, Failure> {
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
    let mut entries = Vec::new();
    for part in value.split(',') {
        let (number, id) = match part.split_once('@') {
            Some((number, id)) => (
                number,
                Some(Uuid::parse_str(id).map_err(|_| Failure::Storage)?),
            ),
            None => (part, None),
        };
        let port = number.parse::<u16>().map_err(|_| Failure::Storage)?;
        if port.to_string() != number || entries.len() == 8 {
            return Err(Failure::Storage);
        }
        entries.push((port, id));
    }
    validate(&entries).map_err(|_| Failure::Storage)?;
    Ok(entries)
}

fn validate(entries: &[(u16, Option<Uuid>)]) -> Result<(), Failure> {
    let numbers = entries
        .iter()
        .map(|(p, _)| p.to_string())
        .collect::<Vec<_>>()
        .join(",");
    configured(&numbers).ok_or(Failure::Port)?;
    Ok(())
}

fn persist(folder: &Path, entries: &[(u16, Option<Uuid>)]) -> Result<(), Failure> {
    if entries.is_empty() {
        return private_file::remove(&folder.join(FILE)).map_err(|_| Failure::Storage);
    }
    let text = entries
        .iter()
        .map(|(port, id)| id.map_or_else(|| port.to_string(), |id| format!("{port}@{id}")))
        .collect::<Vec<_>>()
        .join(",");
    private_file::write(folder, FILE, text.as_bytes()).map_err(|_| Failure::Storage)
}

fn apply(folder: &Path, environment: Vec<u16>, request: Request) -> Result<Ports, Failure> {
    let mut entries = saved(folder)?;
    match request {
        Request::Read => (),
        Request::Add {
            confirmed: false, ..
        } => return Err(Failure::Consent),
        Request::Add { port, key, .. } => {
            if environment.contains(&port) {
                return Err(Failure::Port);
            }
            entries.push((port, None));
            validate(&entries)?;
            let id = key.map(|key| credential::save(port, &key)).transpose()?;
            entries.last_mut().ok_or(Failure::Port)?.1 = id;
            if let Err(error) = persist(folder, &entries) {
                if let Some(id) = id {
                    credential::remove(port, id).map_err(|_| Failure::Cleanup)?;
                }
                return Err(error);
            }
        }
        Request::Remove { port } => {
            let index = entries
                .iter()
                .position(|(p, _)| *p == port)
                .ok_or(Failure::Port)?;
            let (_, id) = entries.remove(index);
            persist(folder, &entries)?;
            if let Some(id) = id {
                credential::remove(port, id).map_err(|_| Failure::Cleanup)?;
            }
        }
    }
    Ok(Ports {
        saved: entries.iter().map(|(p, _)| *p).collect(),
        authenticated: entries
            .iter()
            .filter_map(|(p, id)| id.map(|_| *p))
            .collect(),
        environment,
    })
}

fn folder() -> Result<std::path::PathBuf, Failure> {
    Ok(process_config_dir()
        .filter(|p| p.is_absolute())
        .ok_or(Failure::Storage)?
        .join("local-models"))
}

pub(super) fn authorization(port: u16) -> Result<Option<hyper::header::HeaderValue>, Failure> {
    let dir = folder()?;
    let find = || Ok::<_, Failure>(saved(&dir)?.into_iter().find(|(p, _)| *p == port));
    match find()? {
        Some((_, Some(id))) => {
            let header = credential::load(port, id)?;
            if find()? != Some((port, Some(id))) {
                return Err(Failure::Consent);
            }
            Ok(Some(header))
        }
        Some((_, None)) => Ok(None),
        None if environment().contains(&port) => Ok(None),
        None => Err(Failure::Consent),
    }
}

/// Read or change this OS user's trusted ports. No connection is opened.
///
/// # Errors
/// Refuses invalid ports, unconfirmed additions and unsafe or unreadable storage.
pub fn settings(request: Request) -> Result<Ports, Failure> {
    let folder = folder()?;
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
            key: None,
        };
        assert!(
            run(Request::Add {
                port: 8080,
                confirmed: false,
                key: None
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
        assert_eq!(run(Request::Read).unwrap().saved, Vec::<u16>::new());
    }

    #[test]
    fn local_agent_settings_hide_credential_references() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("local-models");
        let entries = vec![(8080, None), (9090, Some(Uuid::new_v4()))];
        persist(&folder, &entries).unwrap();
        assert_eq!(entries, saved(&folder).unwrap());
        let ports = apply(&folder, vec![], Request::Read).unwrap();
        assert_eq!(
            serde_json::to_value(ports).unwrap(),
            serde_json::json!({
                "saved":[8080,9090],"authenticated":[9090],"environment":[]
            })
        );
        private_file::write(&folder, FILE, b"8080,9090@invalid").unwrap();
        assert!(saved(&folder).is_err());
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
