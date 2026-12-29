//! Own the initial system-Docker setup at the local administrator boundary.
use std::{
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::json;

use super::{EngineKind, Managed, SettingsFault, read};
use crate::execution::{Fault, files::Store};

const SETTINGS: &str = "settings.json";
const PAIR: &str = "control/hub-pair.json";

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SetupObservation {
    NotConfigured,
    SettingsSaved,
    PairingRetained,
}

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("run Hosting setup as root")]
    Root,
    #[error("the account of the Anima daemon could not be resolved, or it is root")]
    DaemonUser,
    #[error("Hosting settings or pairing state already exist. Review them locally.")]
    Existing,
    #[error("the system clock is earlier than the Unix epoch")]
    Clock,
    #[error(transparent)]
    Invalid(#[from] SettingsFault),
    #[error(transparent)]
    Store(#[from] Fault),
}

/// Observe the private setup files without opening them or changing state.
///
/// # Errors
/// The caller lacks local authority, or the store or its files cannot be observed safely.
pub fn observe_setup(root: &Path) -> Result<SetupObservation, SetupError> {
    require_root()?;
    let store = Store::observe(root)?;
    let target = root.join(SETTINGS);
    let pair = root.join(PAIR);
    if store.has_private_file(target.to_str().ok_or(Fault::UnsafePlan)?)? {
        return Ok(SetupObservation::SettingsSaved);
    }
    if store.has_private_file(pair.to_str().ok_or(Fault::UnsafePlan)?)? {
        return Ok(SetupObservation::PairingRetained);
    }
    Ok(SetupObservation::NotConfigured)
}

fn require_root() -> Result<(), SetupError> {
    if rustix::process::geteuid().is_root() {
        Ok(())
    } else {
        Err(SetupError::Root)
    }
}

/// Create the first local settings file for the installed daemon and the system Docker engine.
/// `accepted` names the account whose daemon may use the socket: the `anima-daemon` system
/// account when it is `None` (`AnimaOS`), else the account with that user id (the daemon of a
/// person, task H32). "Graphics processors" is on when `graphics` is a GPU that a container can
/// use (OD-HOST-125, task H285).
///
/// # Errors
/// The caller lacks local authority, the account is root or unknown, existing configuration is
/// present, or the settings cannot be validated or committed.
pub fn install_system_docker(
    root: &Path,
    (docker, compose): (&str, &str),
    accepted: Option<u32>,
    graphics: Option<super::Found>,
) -> Result<(), SetupError> {
    require_root()?;
    let user = match accepted {
        None => nix::unistd::User::from_name("anima-daemon"),
        Some(uid) => nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid)),
    }
    .ok()
    .flatten()
    .filter(|user| !user.uid.is_root())
    .ok_or(SetupError::DaemonUser)?;
    let set_on_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| SetupError::Clock)?
        .as_secs();
    let text = Managed {
        engine: EngineKind::System,
        socket: "/run/docker.sock".to_owned(),
        docker: docker.to_owned(),
        compose: compose.to_owned(),
        accepted_user: user.uid.as_raw(),
        set_on_at,
    }
    .settings_text(graphics.is_some_and(super::Found::turns_on));
    read(&text)?;
    let target = root.join(SETTINGS);
    let pair = root.join(PAIR);
    let store = Store::open(root)?;
    if store.has_private_file(pair.to_str().ok_or(Fault::UnsafePlan)?)? {
        return Err(SetupError::Existing);
    }
    match store.create(target.to_str().ok_or(Fault::UnsafePlan)?, text.as_bytes()) {
        Err(Fault::Storage(io::ErrorKind::AlreadyExists)) => Err(SetupError::Existing),
        result => result.map_err(SetupError::from),
    }
}

/// Reads the settings of `root`, applies `change` to the members of the file and writes it again;
/// each other member stays as it is. The text is read as settings before and after the change.
fn rewrite(
    root: &Path,
    change: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>) -> Result<(), SettingsFault>,
) -> Result<(), SetupError> {
    require_root()?;
    let target = root.join(SETTINGS);
    let target = target.to_str().ok_or(Fault::UnsafePlan)?;
    let store = Store::open(root)?;
    let bytes = store.read_small_file(target, super::LARGEST_SETTINGS as u64)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| SettingsFault::NotJson)?;
    read(text)?;
    let mut value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| SettingsFault::NotJson)?;
    change(
        value
            .as_object_mut()
            .ok_or(SettingsFault::ValueNotPermitted)?,
    )?;
    let text = format!("{value}\n");
    read(&text)?;
    store.write(target, text.as_bytes())?;
    Ok(())
}

/// Turns "public" on or off for one port of one application (K10 Section 6.4.2, "Public
/// ports"). Only the administrator runs it; the other members of the file stay as they are.
///
/// # Errors
/// The caller lacks local authority, the entry is not permitted, the file is missing or not
/// valid, or it cannot be replaced.
pub fn set_public(
    root: &Path,
    (application, port): (&str, u16),
    public: bool,
) -> Result<(), SetupError> {
    require_root()?;
    if !crate::forms::is_uuid(application) || !super::may_be_public(port) {
        return Err(SetupError::Invalid(SettingsFault::ValueNotPermitted));
    }
    rewrite(root, |members| {
        let entry = json!({ "application": application, "port": port });
        let list = members
            .entry("publicPorts")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(SettingsFault::ValueNotPermitted)?;
        list.retain(|present| present != &entry);
        if public {
            list.push(entry);
        }
        Ok(())
    })
}

/// Turns "Graphics processors" on or off (K10 Section 6.4.2, version 0.11). Only the
/// administrator runs it; the other members of the file stay as they are.
///
/// # Errors
/// The caller lacks local authority, or the file is missing, not valid, or cannot be replaced.
pub fn set_graphics_processors(root: &Path, on: bool) -> Result<(), SetupError> {
    rewrite(root, |members| {
        members.insert("graphicsProcessors".to_owned(), json!(on));
        Ok(())
    })
}
