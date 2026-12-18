//! Puts the legacy installation back: its unit, which starts its program again, and no file of
//! the layout that the bootstrap made. The daemon's own folder is not touched, so the legacy daemon
//! finds its enrolment, its token and its files as it left them (ROL-018). Each step can run again:
//! a rollback that a stop cut short is finished by the next run.

use std::path::Path;

use super::files;
use super::journal::{self, Journal, Phase};
use super::layout::{DAEMON_UNIT, Paths, UPDATE_PATH, UPDATE_UNIT};
use super::machine::Machine;

/// Why the legacy installation is not back. Names a step, never a value of a file.
#[derive(Debug, thiserror::Error)]
pub enum RollbackError {
    #[error(
        "the rollback could not {0}; the copy of the legacy unit is in /var/lib/anima-daemon-bootstrap"
    )]
    Step(&'static str),
}

/// Puts the legacy installation of `journal` back, and writes the journal as rolled back.
///
/// # Errors
/// [`RollbackError`] for the first step that must succeed and did not.
pub fn roll_back(
    paths: &Paths,
    journal: &Journal,
    machine: &mut impl Machine,
) -> Result<(), RollbackError> {
    let step = RollbackError::Step;
    // A unit that is not there or not running is no failure here.
    let _ = machine.systemctl(&["disable", "--now", UPDATE_PATH, UPDATE_UNIT]);
    let _ = machine.systemctl(&["stop", DAEMON_UNIT]);
    if journal.made_update_units {
        for name in [UPDATE_UNIT, UPDATE_PATH] {
            files::remove(&paths.unit(name)).map_err(|_| step("remove an update unit"))?;
        }
    }
    put_back_unit(paths)?;
    remove_programs(paths, journal.made_programs)?;
    if journal.made_update_state && paths.update_state.is_dir() {
        std::fs::remove_dir_all(&paths.update_state)
            .map_err(|_| step("remove the state folder of the second unit"))?;
    }
    if !machine.systemctl(&["daemon-reload"]).unwrap_or(false) {
        return Err(step("reload systemd"));
    }
    let _ = machine.systemctl(&["reset-failed", DAEMON_UNIT]);
    if !machine.systemctl(&["start", DAEMON_UNIT]).unwrap_or(false) {
        return Err(step("start the legacy daemon"));
    }
    let done = Journal {
        phase: Phase::RolledBack,
        ..journal.clone()
    };
    files::durable(&paths.journal(), &journal::render(&done), 0o600)
        .map_err(|_| step("write the journal"))
}

/// The copy of the legacy unit goes back to its name. With no copy, the run before stopped before
/// it changed the unit, so the unit in place is the legacy one.
fn put_back_unit(paths: &Paths) -> Result<(), RollbackError> {
    match files::read_plain(&paths.legacy_unit(), 64 * 1024) {
        Ok(bytes) => files::durable(&paths.unit(DAEMON_UNIT), &bytes, 0o644)
            .map_err(|_| RollbackError::Step("put the legacy unit back")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(RollbackError::Step("read the copy of the legacy unit")),
    }
}

/// The program and the updater that the bootstrap wrote, their temporary files, and the folder
/// when the bootstrap made it.
fn remove_programs(paths: &Paths, made: bool) -> Result<(), RollbackError> {
    let step = RollbackError::Step("remove the new program");
    for path in [paths.current(), paths.updater()] {
        for name in [
            path.clone(),
            with_suffix(&path, ".next"),
            with_suffix(&path, ".link"),
        ] {
            files::remove(&name).map_err(|_| RollbackError::Step("remove the new program"))?;
        }
    }
    if made && paths.programs.is_dir() {
        std::fs::remove_dir(&paths.programs).map_err(|_| step)?;
    }
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
