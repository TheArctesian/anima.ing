//! The switch "Threads may start here" and its list of folders (TH33, THR-129): the owner sets them
//! at the machine with `anima-daemon threads here <on | off>` and
//! `anima-daemon threads folders [<folder>...]`. Each command changes only its own member of the
//! settings file that [`super::policy::Policy`] reads before each claim and each start; the
//! ceiling and the targets stay. The hub cannot write the file. A program of the same user can,
//! and that is accepted (OD-THR18).

use std::path::{Path, PathBuf};

use super::policy::{self, Settings, SettingsError};
use crate::config::{
    home::{Home, HomeError},
    private_file::{self, PrivateFileError},
};

#[derive(Debug, thiserror::Error)]
pub enum StartHereError {
    #[error("Enroll this computer before sharing installed model IDs.")]
    Enrollment,
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("{0}")]
    Settings(#[from] SettingsError),
    #[error("{0}")]
    File(#[from] PrivateFileError),
    #[error("{0}: not an absolute path of a folder that exists; nothing was changed")]
    Folder(String),
}

/// Sets the switch and keeps each other setting.
///
/// # Errors
/// [`StartHereError`] when the settings file does not read or cannot be written; it then stays.
pub fn set_switch(dir: &Path, on: bool) -> Result<(), StartHereError> {
    edit(dir, |settings| settings.threads = on)
}

/// Replaces the list with the real paths of `folders` (links and `..` resolved), so that the
/// policy finds each entry as it was set. No folder removes the list: then no start of the hub
/// runs here, even with the switch on.
///
/// # Errors
/// [`StartHereError::Folder`] for the first entry that is not an absolute path of a folder that
/// exists, before anything is written; else as [`set_switch`].
pub fn set_folders(dir: &Path, folders: &[PathBuf]) -> Result<Vec<PathBuf>, StartHereError> {
    let mut real = Vec::with_capacity(folders.len());
    for folder in folders {
        let path = policy::real(folder)
            .filter(|path| path.to_str().is_some())
            .ok_or_else(|| StartHereError::Folder(folder.display().to_string()))?;
        if !real.contains(&path) {
            real.push(path);
        }
    }
    edit(dir, |settings| settings.allowed_folders.clone_from(&real))?;
    Ok(real)
}

fn edit(dir: &Path, change: impl FnOnce(&mut Settings)) -> Result<(), StartHereError> {
    let mut settings = policy::read_file(dir)?;
    change(&mut settings);
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|_| SettingsError::Unreadable)?;
    private_file::write(dir, policy::SETTINGS, &bytes)?;
    Ok(())
}

/// `anima-daemon threads here on` or `off`: sets the switch and says what it means. The daemon
/// reads it before each claim and each start, so it needs no restart.
///
/// # Errors
/// [`StartHereError`] when the daemon folder or the settings cannot be read or written.
pub fn turn_and_say(home: &Home, on: bool) -> Result<(), StartHereError> {
    home.ensure()?;
    set_switch(home.dir(), on)?;
    if !on {
        eprintln!(
            "Threads may not start here. No start and no prompt from the hub is taken; a thread that runs ends its turn and takes no more."
        );
        return Ok(());
    }
    eprintln!("Threads may start here, in the permitted folders.");
    if policy::read_file(home.dir())?.allowed_folders.is_empty() {
        eprintln!(
            "No folder is permitted yet, so no thread of the hub starts: run `anima-daemon threads folders <folder>...`."
        );
    }
    Ok(())
}

/// `anima-daemon threads folders [<folder>...]`: sets the list and says it.
///
/// # Errors
/// As [`set_folders`].
pub fn set_folders_and_say(home: &Home, folders: &[PathBuf]) -> Result<(), StartHereError> {
    home.ensure()?;
    let folders = set_folders(home.dir(), folders)?;
    if folders.is_empty() {
        eprintln!("No folder is permitted: no thread of the hub starts here.");
    } else {
        eprintln!("A thread of the hub may start below:");
        for folder in &folders {
            eprintln!("  {}", folder.display());
        }
    }
    if !policy::read_file(home.dir())?.threads {
        eprintln!(
            "The switch is off: run `anima-daemon threads here on` to let threads start here."
        );
    }
    Ok(())
}

mod workspace;
pub use workspace::first_workspace;

#[cfg(all(test, unix))]
mod tests;

const CONSENT: &str = "remote-code-model-sharing";

fn enrollment(config: &crate::config::Config) -> String {
    format!("{} {}", config.device, config.hub.as_text())
}

/// Share installed model IDs only for this device on this hub.
///
/// # Errors
/// Returns an error if enrollment is missing when enabling, or the private file cannot be saved.
pub fn share_models(home: &Home, on: bool) -> Result<(), StartHereError> {
    home.ensure()?;
    let value = if on {
        enrollment(&home.read_config()?.ok_or(StartHereError::Enrollment)?)
    } else {
        String::new()
    };
    private_file::write(home.dir(), CONSENT, value.as_bytes())?;
    if on {
        eprintln!(
            "The hub will receive installed Ollama and LM Studio model IDs with remote Code targets."
        );
    } else {
        eprintln!("Model sharing is off. The last offer expires within 30 seconds.");
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn shares_models(home: &Home, config: &crate::config::Config) -> bool {
    matches!(private_file::read(&home.dir().join(CONSENT)), Ok(Some(value)) if value.as_slice() == enrollment(config).as_bytes())
}
