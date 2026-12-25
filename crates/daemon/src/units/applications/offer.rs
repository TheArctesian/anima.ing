//! The I/O of `anima-daemon applications on` and `off`: the facts of the machine, the private
//! temporary files, and the run of the fixed commands of [`super::on_steps`] and
//! [`super::off_steps`] after the question in the terminal, or after the password in the window
//! of the system ([`super::dialog`]).

use std::io::{self, IsTerminal as _};
use std::path::Path;
use std::time::Duration;

use tempfile::NamedTempFile;

use super::dialog::{self, DialogError};
use super::facts::{Docker, docker_of, exists, has_docker_right};
use super::isolation;
use super::words::{answer, error_word, said};
use super::{
    Accepted, CLIENT_CONFIGURATION, ENGINE_SOCKET, PROGRAM, PROGRAM_NAME, QUESTION_OFF,
    QUESTION_ON, QUESTION_SETUP, QUESTION_UPDATE, SETTINGS, SETTINGS_NAME, STAGED_CLIENT, UNIT,
    UNIT_FILE, UNIT_TEXT, accepted, off_steps, on_steps, update_steps,
};
use crate::units::launcher::offer::Offer;
use crate::units::plan::SYSTEM_UNIT_FILE;
use crate::units::root_shell;
use crate::units::staged::{LINUX, Source};
use crate::units::step::{Question, Step, source_file};

/// How long the password and the commands may take.
const DEADLINE: Duration = Duration::from_mins(10);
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
    #[error("the commands as root did not complete")]
    Failed,
    #[error("the commands as root did not run to their end: {0}")]
    Run(io::Error),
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
    let folder = program.parent().unwrap_or(Path::new("/"));
    if is_on() {
        return update(program, uid, asker);
    }
    let (found, docker) = docker_of()?;
    for name in [PROGRAM_NAME, SETTINGS_NAME] {
        if !folder.join(name).is_file() {
            return Err(Error::NotBeside(name.to_owned()));
        }
    }
    let account = accepted(uid, exists(SYSTEM_UNIT_FILE)).ok_or(Error::Root)?;
    let isolated = account == Accepted::Person(uid) && has_docker_right(asker, uid)?;
    let texts = Texts::write(uid, isolated)?;
    let mut steps = LINUX.steps(&texts.sources(program)?);
    steps.extend(docker.steps());
    let mut activate = on_steps(found, account);
    if isolated {
        isolation::provision(&mut activate, uid);
    }
    if docker.next_boot() {
        // systemd pulls in docker.service through Requires on the first boot of the image.
        for step in &mut activate {
            step.args.retain(|arg| arg != "--now");
        }
    }
    steps.extend(activate);
    let accepts = match account {
        Accepted::SystemAccount => "the daemon of the anima-daemon account".to_owned(),
        Accepted::Person(_) if isolated => {
            "a separate hosting account without Docker access".to_owned()
        }
        Accepted::Person(uid) => format!("the daemon of user {uid} only"),
    };
    let (first, deadline) = match docker {
        _ if docker.next_boot() => (
            "Docker and Compose will be staged for the next boot. Restart to begin hosting.\n",
            DOCKER_DEADLINE,
        ),
        Docker::Missing(..) => (
            "This machine has no Docker. Anima installs it from the packages of this system.\n",
            DOCKER_DEADLINE,
        ),
        Docker::Runs | Docker::Stopped => ("", DEADLINE),
    };
    let heading = format!(
        "{first}Manage applications lets the hub install and change applications on the system Docker engine. The applications program accepts {accepts}. It needs these commands as root:"
    );
    let question = match asker {
        Asker::Setup => QUESTION_SETUP,
        Asker::Terminal | Asker::Dialog | Asker::Root => QUESTION_ON.into(),
    };
    asked_run((asker, uid), &steps, (&heading, question), deadline)
}

/// Replaces the programs that root runs when the ones in `folder` are different, and keeps the
/// settings.
fn update(program: &Path, uid: u32, asker: Asker) -> Result<Offer, Error> {
    let folder = program.parent().ok_or(Error::Root)?;
    if ![PROGRAM_NAME, SETTINGS_NAME]
        .iter()
        .all(|name| folder.join(name).is_file())
    {
        return Ok(Offer::NotNeeded);
    }
    let isolated = exists(isolation::FILE);
    if isolated
        && !std::fs::read_to_string(isolation::RECORD)
            .map_err(Error::Program)?
            .starts_with(&format!("{uid}:"))
    {
        return Err(Error::Program(io::ErrorKind::PermissionDenied.into()));
    }
    let texts = Texts::write(uid, isolated)?;
    let sources = texts.sources(program)?;
    let current = [
        PROGRAM,
        SETTINGS,
        UNIT_FILE,
        super::CLIENT_FILE,
        isolation::BINARY,
        isolation::FILE,
    ];
    if !sources
        .iter()
        .zip(current)
        .any(|(source, installed)| source.differs_from(Path::new(installed)))
    {
        return Ok(Offer::NotNeeded);
    }
    let mut steps = LINUX.steps(&sources);
    steps.extend(update_steps());
    if isolated {
        isolation::refresh(&mut steps);
    }
    let heading = "The hosting programs beside this daemon are not the ones that run. The update replaces them and starts the applications program again. The settings stay, and the applications keep running. It needs these commands as root:";
    asked_run((asker, uid), &steps, (heading, QUESTION_UPDATE), DEADLINE)
}

/// The two texts that root installs, in private temporary files while root copies them.
struct Texts {
    unit: NamedTempFile,
    client: NamedTempFile,
    worker: Option<NamedTempFile>,
}

impl Texts {
    fn write(uid: u32, isolated: bool) -> Result<Self, Error> {
        Ok(Self {
            worker: isolated
                .then(|| source_file(&isolation::unit(uid)))
                .transpose()
                .map_err(Error::Temporary)?,
            unit: source_file(UNIT_TEXT).map_err(Error::Temporary)?,
            client: source_file(CLIENT_CONFIGURATION).map_err(Error::Temporary)?,
        })
    }

    /// The files that root copies: the programs in `folder`, the unit, the client configuration.
    fn sources(&self, program: &Path) -> Result<Vec<Source>, Error> {
        let folder = program.parent().ok_or(Error::Root)?;
        let read = |name, path: &Path| Source::read(name, path).map_err(Error::Temporary);
        let mut sources = vec![
            read(PROGRAM_NAME, &folder.join(PROGRAM_NAME))?,
            read(SETTINGS_NAME, &folder.join(SETTINGS_NAME))?,
            read(UNIT, self.unit.path())?,
            read(STAGED_CLIENT, self.client.path())?,
        ];
        if let Some(worker) = &self.worker {
            sources.push(read(isolation::WORKER, program)?);
            sources.push(read(isolation::SERVICE, worker.path())?);
        }
        Ok(sources)
    }
}

/// Sets "Manage applications" off, after `asker` asked the person.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off(uid: u32, asker: Asker) -> Result<Offer, Error> {
    if !exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands as root:";
    let words = (heading, QUESTION_OFF.into());
    let mut steps = off_steps();
    if exists(isolation::FILE) {
        steps.splice(0..0, isolation::remove());
    }
    asked_run((asker, uid), &steps, words, DEADLINE)
}

/// Whether "Manage applications" is on: its system unit is installed.
#[must_use]
pub fn is_on() -> bool {
    exists(UNIT_FILE)
}

/// Runs `steps` in one root shell after `asker` asked the person, who is the user `uid`.
/// `deadline` is how long the password and the commands may take together.
fn asked_run(
    (asker, uid): (Asker, u32),
    steps: &[Step],
    (heading, question): (&str, Question<'_>),
    deadline: Duration,
) -> Result<Offer, Error> {
    let script = root_shell::script(steps, &[LINUX.clean_step()]);
    if asker == Asker::Dialog {
        return Ok(dialog::run(&script, deadline)?);
    }
    let is_root = asker == Asker::Root || uid == 0;
    if !is_root && !io::stdin().is_terminal() {
        return Ok(Offer::NoTerminal);
    }
    root_shell::show(heading, steps);
    if !is_root && !root_shell::agreed(question) {
        return Ok(Offer::Declined);
    }
    if root_shell::run(script, is_root, deadline).map_err(Error::Run)? {
        Ok(Offer::Done)
    } else {
        Err(Error::Failed)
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
