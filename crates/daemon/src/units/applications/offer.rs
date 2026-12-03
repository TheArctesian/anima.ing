//! The I/O of `anima-daemon applications on` and `off`: the facts of the machine, the private
//! temporary files, and the run of the fixed commands of [`super::on_steps`] and
//! [`super::off_steps`] after the question in the terminal.

use std::io::{self, IsTerminal as _, Write as _};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use super::{
    Accepted, CLIENT_CONFIGURATION, ENGINE_SOCKET, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON,
    SETTINGS_NAME, Sources, UNIT_FILE, UNIT_TEXT, accepted, off_steps, on_steps, programs,
};
use crate::units::launcher::elevation;
use crate::units::launcher::offer::{Offer, OfferError, confirmed_run};
use crate::units::plan::SYSTEM_UNIT_FILE;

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
}

/// Sets "Manage applications" on for the user `uid` with the programs beside `program`, after
/// the question when `uid` is not root.
///
/// # Errors
/// [`Error`] when the machine has no system engine, a program is missing, or a command fails.
pub fn on(program: &Path, uid: u32) -> Result<Offer, Error> {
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
    let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
        return Ok(Offer::NoTerminal);
    };
    let unit = private_file(UNIT_TEXT)?;
    let client = private_file(CLIENT_CONFIGURATION)?;
    let sources = Sources {
        folder,
        unit: unit.path(),
        client: client.path(),
    };
    let steps = on_steps(elevation, &sources, found, account);
    let heading = match account {
        Accepted::SystemAccount => {
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of the anima-daemon account. It needs these commands:".to_owned()
        }
        Accepted::Person(uid) => format!(
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of user {uid} only. It needs these commands:"
        ),
    };
    Ok(confirmed_run(elevation, &steps, (&heading, QUESTION_ON))?)
}

/// Sets "Manage applications" off, after the question when `uid` is not root.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off(uid: u32) -> Result<Offer, Error> {
    if !exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
        return Ok(Offer::NoTerminal);
    };
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands:";
    Ok(confirmed_run(
        elevation,
        &off_steps(elevation),
        (heading, QUESTION_OFF),
    )?)
}

/// Sets "Manage applications" on or off for the user that runs this program, and says the result
/// on standard error.
///
/// # Errors
/// As [`on`] and [`off`].
pub fn turn_and_say(turn_on: bool) -> Result<(), Error> {
    let uid = crate::config::private_file::running_user().map_err(Error::Program)?;
    let done = if turn_on {
        let program = std::env::current_exe().map_err(Error::Program)?;
        on(&program.canonicalize().unwrap_or(program), uid)?
    } else {
        off(uid)?
    };
    eprintln!("{}", said(turn_on, &done));
    Ok(())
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
