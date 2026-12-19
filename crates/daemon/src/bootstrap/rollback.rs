//! Puts the legacy installation back: its unit, which starts its program again, and no file of
//! the layout that the bootstrap made. The daemon's own folder is not touched, so the legacy daemon
//! finds its enrolment, its token and its files as it left them (ROL-018). Each step can run again:
//! a rollback that a stop cut short is finished by the next run. The legacy unit comes back with
//! its mode, its owner and its enabled state, and only from the copy of the same run (its SHA-256
//! is in the journal). The copy is removed once the journal says "rolled back", so no later run can
//! take it for its own.

use super::files;
use super::journal::{self, Journal, KeptUnit, Phase};
use super::layout::{DAEMON_UNIT, Paths, UPDATE_PATH_FILE, UPDATE_UNIT_FILE};
use super::legacy;
use super::machine::Machine;
use super::setup::{self, MAX_UNIT_BYTES};

/// Why the legacy installation is not back. Names a step, never a value of a file.
#[derive(Clone, Debug, thiserror::Error)]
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
    let _ = machine.systemctl(&["disable", "--now", UPDATE_PATH_FILE, UPDATE_UNIT_FILE]);
    let _ = machine.systemctl(&["stop", DAEMON_UNIT]);
    if journal.made_update_units {
        for name in [UPDATE_UNIT_FILE, UPDATE_PATH_FILE] {
            files::remove(&paths.unit(name)).map_err(|_| step("remove an update unit"))?;
        }
    }
    put_back_unit(paths, &journal.legacy_unit)?;
    remove_programs(paths, journal.made_programs)?;
    if journal.made_update_state && paths.update.own.is_dir() {
        std::fs::remove_dir_all(&paths.update.own)
            .map_err(|_| step("remove the state folder of the second unit"))?;
    }
    if !machine.systemctl(&["daemon-reload"]).unwrap_or(false) {
        return Err(step("reload systemd"));
    }
    let _ = machine.systemctl(&["reset-failed", DAEMON_UNIT]);
    let state = if journal.legacy_unit.enabled {
        "enable"
    } else {
        "disable"
    };
    if !machine.systemctl(&[state, DAEMON_UNIT]).unwrap_or(false) {
        return Err(step("give the legacy unit its enabled state again"));
    }
    if !machine.systemctl(&["start", DAEMON_UNIT]).unwrap_or(false) {
        return Err(step("start the legacy daemon"));
    }
    let done = Journal {
        phase: Phase::RolledBack,
        ..journal.clone()
    };
    files::durable(&paths.journal(), &journal::render(&done), 0o600)
        .map_err(|_| step("write the journal"))?;
    files::remove(&paths.legacy_unit()).map_err(|_| step("remove the copy of the legacy unit"))
}

/// The copy of the legacy unit goes back to its name, with its mode and its owner, when it is the
/// copy of `kept`. With no copy, the run before stopped before it changed the unit (the copy is
/// written before the journal), so the unit in place is the legacy one, unless it starts the new
/// program.
fn put_back_unit(paths: &Paths, kept: &KeptUnit) -> Result<(), RollbackError> {
    let unit = paths.unit(DAEMON_UNIT);
    let limit = usize::try_from(MAX_UNIT_BYTES).unwrap_or(usize::MAX);
    match files::read_plain(&paths.legacy_unit(), limit) {
        Ok(bytes) if setup::sha256_of(&bytes) == kept.sha256 => {
            let back = RollbackError::Step("put the legacy unit back");
            files::durable(&unit, &bytes, kept.mode & 0o777).map_err(|_| back.clone())?;
            std::os::unix::fs::lchown(&unit, Some(kept.uid), Some(kept.gid)).map_err(|_| back)
        }
        Ok(_) => Err(RollbackError::Step(
            "put the legacy unit back: its copy is not the one of this run",
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if starts_new_program(paths) {
                Err(RollbackError::Step("find the copy of the legacy unit"))
            } else {
                Ok(())
            }
        }
        Err(_) => Err(RollbackError::Step("read the copy of the legacy unit")),
    }
}

/// Whether the daemon unit in place starts the program of the second unit.
fn starts_new_program(paths: &Paths) -> bool {
    let limit = usize::try_from(MAX_UNIT_BYTES).unwrap_or(usize::MAX);
    files::read_plain(&paths.unit(DAEMON_UNIT), limit).is_ok_and(|bytes| {
        legacy::read_unit(&String::from_utf8_lossy(&bytes))
            .exec
            .unwrap_or_default()
            .iter()
            .any(|command| {
                legacy::words(command)
                    .and_then(|words| words.into_iter().next())
                    .is_some_and(|program| std::path::Path::new(&program) == paths.current())
            })
    })
}

/// The program and the updater that the bootstrap wrote, their temporary files, and the folder
/// when the bootstrap made it. In a folder that it made, the previous and the older program are
/// those of a second unit that acted before the check (a cut run of a bootstrap from before the
/// final U11 pass, B1), so they go too and the folder can be removed.
fn remove_programs(paths: &Paths, made: bool) -> Result<(), RollbackError> {
    let step = RollbackError::Step("remove the new program");
    let mut programs = vec![paths.current(), paths.updater()];
    if made {
        programs.extend([paths.update.previous(), paths.update.older()]);
    }
    for path in programs {
        for name in [
            path.clone(),
            files::next_to(&path, ".next"),
            files::next_to(&path, ".link"),
        ] {
            files::remove(&name).map_err(|_| RollbackError::Step("remove the new program"))?;
        }
    }
    if made && paths.update.programs.is_dir() {
        std::fs::remove_dir(&paths.update.programs).map_err(|_| step)?;
    }
    Ok(())
}
