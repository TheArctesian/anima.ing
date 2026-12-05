//! The I/O of `anima-daemon applications on` and `off`: the facts of the machine, the private
//! temporary files, and the run of the fixed commands of [`super::on_steps`] and
//! [`super::off_steps`] after the question in the terminal, or after the password in the window
//! of the system ([`super::dialog`]).

use std::io::{self, IsTerminal as _, Write as _};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use super::dialog::{self, DialogError};
use super::{
    Accepted, CLIENT_CONFIGURATION, ENGINE_SOCKET, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON,
    SETTINGS_NAME, Sources, UNIT_FILE, UNIT_TEXT, accepted, off_steps, on_steps, programs,
};
use crate::units::launcher::offer::{Offer, OfferError, confirmed_run};
use crate::units::launcher::{Elevation, elevation};
use crate::units::plan::SYSTEM_UNIT_FILE;
use crate::units::step::Step;

/// Why "Manage applications" did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "no system Docker engine: {ENGINE_SOCKET} is not a socket of root. An engine of a user (a rootless Docker) is not supported yet."
    )]
    NoSystemEngine,
    #[error(
        "the Docker programs were not found: install the Docker engine with its Compose plug-in"
    )]
    NoDockerPrograms,
    #[error("{0} is not beside the daemon program")]
    NotBeside(String),
    #[error("run this command as the person whose daemon takes the container work, not as root")]
    Root,
    #[error(
        "this user can use Docker directly, most often as a member of the group docker. The applications program refuses a daemon that has the Docker right (R-226). Remove the user from the group, log in again, and run this command again."
    )]
    DockerRight,
    #[error("this program or its user could not be read: {0}")]
    Program(io::Error),
    #[error("a temporary file: {0}")]
    Temporary(io::Error),
    #[error(transparent)]
    Admin(#[from] OfferError),
    #[error(transparent)]
    Dialog(#[from] DialogError),
}

/// Who asks the person before the commands run as root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The question in the terminal, then `sudo`.
    Terminal,
    /// The window of the system, through `pkexec` (the desktop application).
    Dialog,
}

/// Sets "Manage applications" on for the user `uid` with the programs beside `program`, after
/// `asker` asked the person.
///
/// # Errors
/// [`Error`] when the machine has no system engine, a program is missing, or a command fails.
pub fn on(program: &Path, uid: u32, asker: Asker) -> Result<Offer, Error> {
    if exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    if !is_system_engine(Path::new(ENGINE_SOCKET)) {
        return Err(Error::NoSystemEngine);
    }
    let found = programs(exists).ok_or(Error::NoDockerPrograms)?;
    let folder = program.parent().unwrap_or(Path::new("/"));
    for name in [PROGRAM_NAME, SETTINGS_NAME] {
        if !folder.join(name).is_file() {
            return Err(Error::NotBeside(name.to_owned()));
        }
    }
    let account = accepted(uid, exists(SYSTEM_UNIT_FILE)).ok_or(Error::Root)?;
    if account == Accepted::Person(uid) && can_write(ENGINE_SOCKET) {
        return Err(Error::DockerRight);
    }
    let unit = private_file(UNIT_TEXT)?;
    let client = private_file(CLIENT_CONFIGURATION)?;
    let sources = Sources {
        folder,
        unit: unit.path(),
        client: client.path(),
    };
    let steps = |elevation| on_steps(elevation, &sources, found, account);
    let heading = match account {
        Accepted::SystemAccount => {
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of the anima-daemon account. It needs these commands:".to_owned()
        }
        Accepted::Person(uid) => format!(
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of user {uid} only. It needs these commands:"
        ),
    };
    asked_run(asker, uid, &steps, (&heading, QUESTION_ON))
}

/// Sets "Manage applications" off, after `asker` asked the person.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off(uid: u32, asker: Asker) -> Result<Offer, Error> {
    if !exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands:";
    asked_run(asker, uid, &off_steps, (heading, QUESTION_OFF))
}

/// Whether "Manage applications" is on: its system unit is installed.
#[must_use]
pub fn is_on() -> bool {
    exists(UNIT_FILE)
}

fn asked_run(
    asker: Asker,
    uid: u32,
    steps: &dyn Fn(Elevation) -> Vec<Step>,
    words: (&str, &str),
) -> Result<Offer, Error> {
    match asker {
        Asker::Terminal => {
            let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
                return Ok(Offer::NoTerminal);
            };
            Ok(confirmed_run(elevation, &steps(elevation), words)?)
        }
        Asker::Dialog => Ok(dialog::run(&steps(Elevation::Root))?),
    }
}

/// Sets "Manage applications" on or off for the user that runs this program, and says the result
/// on standard error.
///
/// # Errors
/// As [`on`] and [`off`].
pub fn turn_and_say(turn_on: bool) -> Result<(), Error> {
    let done = turn(turn_on, Asker::Terminal)?;
    eprintln!("{}", said(turn_on, &done));
    Ok(())
}

/// Sets "Manage applications" on or off after the window of the system, and gives one fixed word
/// for the desktop application: the error itself goes to standard error only.
#[must_use]
pub fn turn_and_answer(turn_on: bool) -> &'static str {
    match turn(turn_on, Asker::Dialog) {
        Ok(done) => answer(turn_on, &done),
        Err(error) => {
            eprintln!("{error}");
            error_word(&error)
        }
    }
}

fn turn(turn_on: bool, asker: Asker) -> Result<Offer, Error> {
    let uid = crate::config::private_file::running_user().map_err(Error::Program)?;
    if turn_on {
        let program = std::env::current_exe().map_err(Error::Program)?;
        on(&program.canonicalize().unwrap_or(program), uid, asker)
    } else {
        off(uid, asker)
    }
}

/// The word of the desktop application for each result of [`on`] or [`off`].
#[must_use]
pub fn answer(turned_on: bool, offer: &Offer) -> &'static str {
    match (turned_on, offer) {
        (true, Offer::Done) => "on",
        (false, Offer::Done) => "off",
        (true, Offer::NotNeeded) => "already-on",
        (false, Offer::NotNeeded) => "already-off",
        (_, Offer::Declined) => "declined",
        (_, Offer::NoTerminal) => "failed",
    }
}

/// The word of the desktop application for each [`Error`].
#[must_use]
pub fn error_word(error: &Error) -> &'static str {
    match error {
        Error::NoSystemEngine => "no-engine",
        Error::NoDockerPrograms => "no-docker",
        Error::NotBeside(_) => "not-beside",
        Error::Root => "root",
        Error::DockerRight => "docker-right",
        Error::Dialog(DialogError::NoPkexec) => "no-dialog",
        Error::Dialog(DialogError::TimedOut) => "timed-out",
        Error::Program(_) | Error::Temporary(_) | Error::Admin(_) | Error::Dialog(_) => "failed",
    }
}

/// The line on standard error for each result of [`on`] or [`off`].
#[must_use]
fn said(turned_on: bool, offer: &Offer) -> &'static str {
    match (turned_on, offer) {
        (true, Offer::NotNeeded) => "Manage applications is already on.",
        (true, Offer::Done) => {
            "Manage applications is on. The hub can now queue container work for this machine."
        }
        (false, Offer::NotNeeded) => "Manage applications is already off.",
        (false, Offer::Done) => {
            "Manage applications is off. The applications that Anima installed keep running."
        }
        (_, Offer::Declined) => "Nothing changed.",
        (_, Offer::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}

fn exists(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// The real socket of the engine is a socket that root owns (Section 4.1: a system engine).
fn is_system_engine(path: &Path) -> bool {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    std::fs::metadata(real).is_ok_and(|found| found.file_type().is_socket() && found.uid() == 0)
}

/// This process can write the socket: the same right that the startup check refuses.
fn can_write(path: &str) -> bool {
    rustix::fs::access(path, rustix::fs::Access::WRITE_OK).is_ok()
}

fn private_file(text: &str) -> Result<tempfile::NamedTempFile, Error> {
    let mut file = tempfile::NamedTempFile::new().map_err(Error::Temporary)?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.flush())
        .map_err(Error::Temporary)?;
    Ok(file)
}
