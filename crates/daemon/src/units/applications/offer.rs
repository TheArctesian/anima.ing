//! The I/O of `anima-daemon applications on` and `off`: the facts of the machine, the private
//! temporary files, and the run of the fixed commands of [`super::on_steps`] and
//! [`super::off_steps`] after the question in the terminal, or after the password in the window
//! of the system ([`super::dialog`]).

use std::io::{self, IsTerminal as _};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::dialog::{self, DialogError};
use super::docker::{self, Packages};
use super::{
    Accepted, CLIENT_CONFIGURATION, DOCKER, ENGINE_SOCKET, PROGRAM_NAME, Programs, QUESTION_OFF,
    QUESTION_ON, QUESTION_SETUP, SETTINGS_NAME, Sources, UNIT_FILE, UNIT_TEXT, accepted, off_steps,
    on_steps, programs,
};
use crate::units::launcher::offer::{Offer, OfferError, confirmed_run};
use crate::units::launcher::{ADMIN_DEADLINE, Elevation, elevation};
use crate::units::plan::SYSTEM_UNIT_FILE;
use crate::units::step::{Question, Step, source_file};

/// With the packages of Docker.
const DOCKER_DEADLINE: Duration = Duration::from_mins(40);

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
    #[error("only root sets hosting up for a different user")]
    NotRoot,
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
    /// As [`Self::Terminal`], from the setup of a new node: Enter is yes.
    Setup,
    /// The window of the system, through `pkexec` (the desktop application).
    Dialog,
    /// Nobody: root runs the setup of a server for the user of its daemon.
    Root,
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
    let (found, docker) = docker_of()?;
    let folder = program.parent().unwrap_or(Path::new("/"));
    for name in [PROGRAM_NAME, SETTINGS_NAME] {
        if !folder.join(name).is_file() {
            return Err(Error::NotBeside(name.to_owned()));
        }
    }
    let account = accepted(uid, exists(SYSTEM_UNIT_FILE)).ok_or(Error::Root)?;
    if account == Accepted::Person(uid) && has_docker_right(asker, uid)? {
        return Err(Error::DockerRight);
    }
    let unit = source_file(UNIT_TEXT).map_err(Error::Temporary)?;
    let client = source_file(CLIENT_CONFIGURATION).map_err(Error::Temporary)?;
    let sources = Sources {
        folder,
        unit: unit.path(),
        client: client.path(),
    };
    let steps = |elevation| {
        let mut steps = docker.steps(elevation);
        steps.extend(on_steps(elevation, &sources, found, account));
        steps
    };
    let heading = match account {
        Accepted::SystemAccount => {
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of the anima-daemon account. It needs these commands:".to_owned()
        }
        Accepted::Person(uid) => format!(
            "Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts the daemon of user {uid} only. It needs these commands:"
        ),
    };
    let heading = match docker {
        Docker::Missing(_) => format!(
            "This machine has no Docker. Anima installs it from the packages of this system.\n{heading}"
        ),
        Docker::Runs | Docker::Stopped => heading,
    };
    let question = match asker {
        Asker::Setup => QUESTION_SETUP,
        Asker::Terminal | Asker::Dialog | Asker::Root => QUESTION_ON.into(),
    };
    let deadline = match docker {
        Docker::Missing(_) => DOCKER_DEADLINE,
        Docker::Runs | Docker::Stopped => ADMIN_DEADLINE,
    };
    asked_run(asker, uid, (&steps, deadline), (&heading, question))
}

/// The Docker of the system.
enum Docker {
    Runs,
    /// The programs are installed and the engine does not run.
    Stopped,
    Missing(Packages),
}

impl Docker {
    fn steps(&self, elevation: Elevation) -> Vec<Step> {
        match self {
            Self::Runs => Vec::new(),
            Self::Stopped => vec![docker::start_step(elevation)],
            Self::Missing(packages) => packages.install_steps(elevation),
        }
    }
}

fn docker_of() -> Result<(Programs, Docker), Error> {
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
        .map(|packages| (docker::PROGRAMS, Docker::Missing(packages)))
        .ok_or(Error::NoDockerPrograms)
}

const DOCKER_UNITS: [&str; 2] = [
    "/usr/lib/systemd/system/docker.service",
    "/etc/systemd/system/docker.service",
];

/// Sets "Manage applications" off, after `asker` asked the person.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off(uid: u32, asker: Asker) -> Result<Offer, Error> {
    if !exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands:";
    asked_run(
        asker,
        uid,
        (&off_steps, ADMIN_DEADLINE),
        (heading, QUESTION_OFF.into()),
    )
}

/// Whether "Manage applications" is on: its system unit is installed.
#[must_use]
pub fn is_on() -> bool {
    exists(UNIT_FILE)
}

/// `steps` are the commands; `deadline` is how long the window of the system and the commands may take.
fn asked_run(
    asker: Asker,
    uid: u32,
    (steps, deadline): (&dyn Fn(Elevation) -> Vec<Step>, Duration),
    words: (&str, Question<'_>),
) -> Result<Offer, Error> {
    match asker {
        Asker::Terminal | Asker::Setup => {
            let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
                return Ok(Offer::NoTerminal);
            };
            Ok(confirmed_run(elevation, &steps(elevation), words)?)
        }
        Asker::Root => Ok(confirmed_run(
            Elevation::Root,
            &steps(Elevation::Root),
            words,
        )?),
        Asker::Dialog => Ok(dialog::run(&steps(Elevation::Root), deadline)?),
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

/// Sets "Manage applications" on in the setup of a new node, and says the result on standard error.
/// With no terminal nothing is asked and nothing changes.
///
/// # Errors
/// As [`on`].
pub fn set_up_and_say() -> Result<(), Error> {
    let offer = turn(true, Asker::Setup)?;
    match offer {
        Offer::NoTerminal => {}
        Offer::Declined => eprintln!(
            "This machine does not host applications. Set it on later with `anima-daemon applications on`."
        ),
        Offer::Done | Offer::NotNeeded => eprintln!("{}", said(true, &offer)),
    }
    Ok(())
}

/// Sets "Manage applications" on for the daemon of the user `uid`, with no question, and says the
/// result on standard error. The setup of a server runs it as root.
///
/// # Errors
/// [`Error::NotRoot`] for a user that is not root; else as [`on`].
pub fn set_up_for_and_say(uid: u32) -> Result<(), Error> {
    if crate::config::private_file::running_user().map_err(Error::Program)? != 0 {
        return Err(Error::NotRoot);
    }
    let program = std::env::current_exe().map_err(Error::Program)?;
    let done = on(&program.canonicalize().unwrap_or(program), uid, Asker::Root)?;
    eprintln!("{}", said(true, &done));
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
        Error::NotRoot
        | Error::Program(_)
        | Error::Temporary(_)
        | Error::Admin(_)
        | Error::Dialog(_) => "failed",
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
/// Whether the user `uid` can use Docker directly (R-226). Root reads it from the groups of the
/// user, because its own right to the socket says nothing of the user.
fn has_docker_right(asker: Asker, uid: u32) -> Result<bool, Error> {
    if asker != Asker::Root {
        return Ok(can_write(ENGINE_SOCKET));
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

fn can_write(path: &str) -> bool {
    rustix::fs::access(path, rustix::fs::Access::WRITE_OK).is_ok()
}
