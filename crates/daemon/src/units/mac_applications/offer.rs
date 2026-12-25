//! The I/O of `anima-daemon applications on` and `off` on a Mac: the facts of the machine, the
//! folders of the user, the private temporary file, and the run of the fixed commands of
//! [`super::on_steps`] and [`super::off_steps`] as root, after the question in the terminal or
//! after the password in the window of the system. The page of the desktop application gets one
//! fixed word; an error goes to standard error only (LOG-007).

use std::fs;
use std::io::{self, IsTerminal as _};
use std::path::Path;
use std::time::Duration;

use super::{
    Folders, PLIST, PROGRAM, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, QUESTION_SETUP,
    QUESTION_UPDATE, SETTINGS_NAME, SETTINGS_PROGRAM, STAGED_PLIST, docker,
    facts::docker_steps,
    helpers_step, off_steps, on_steps, plist_text,
    prepare::{open_at_login, prepare, remove_pair},
    root::as_root,
    signature_steps, update_steps,
    words::{answer, error_word, said},
};
use crate::hub::peer::{Expected, Program};
use crate::units::native_jobs::offer::Done;
use crate::units::root_shell;
use crate::units::staged::{MAC, Source};
use crate::units::step::{Question, Step, source_file};

/// How long the password, a start of Docker Desktop and the commands as root may take.
const DEADLINE: Duration = Duration::from_mins(10);
/// With the download and the first start of Docker Desktop.
const DOCKER_DEADLINE: Duration = Duration::from_mins(40);

/// Why "Manage applications" did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "the Docker engine of this user does not run: start the one that you use (Docker Desktop, OrbStack or Colima), then run this command again"
    )]
    NoEngine,
    #[error(
        "nobody is logged in at the screen of this Mac, and Docker Desktop starts only there: log in at the Mac as this user (Screen Sharing works too), then run `anima-daemon applications on`"
    )]
    NoSession,
    #[error("the Docker programs were not found: install Docker Desktop")]
    NoDockerPrograms,
    #[error("{0} is not beside the daemon program")]
    NotBeside(String),
    #[error("run this command as the person who owns the Docker engine, not as root")]
    Root,
    #[error("a Mac is set up by its own user: run `anima-daemon applications setup` as that user")]
    ServerOnly,
    #[error("the home folder is too long for the socket of the applications program")]
    SocketPath,
    #[error("the name of this user cannot be read")]
    User,
    #[error("the signature of this daemon cannot be read")]
    Signature,
    #[error("a folder of the applications program cannot be made: {0}")]
    Folder(io::Error),
    #[error("a temporary file: {0}")]
    Temporary(io::Error),
    #[error("the commands as root did not run to their end: {0}")]
    Run(io::Error),
    #[error("the commands as root did not complete")]
    Failed,
    #[error("the commands as root did not end in time")]
    TimedOut,
}

/// Who asks the person before the commands run as root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The question in the terminal, then `sudo`.
    Terminal,
    /// As [`Self::Terminal`], from the setup of a new node: Enter is yes.
    Setup,
    /// The window of the system, through `osascript` (the desktop application).
    Dialog,
}

/// Whether "Manage applications" is on: its launch daemon is installed.
#[must_use]
pub fn is_on() -> bool {
    Path::new(PLIST).exists()
}

/// Sets "Manage applications" on for the user `uid` with the home folder `home` and the programs
/// beside `program`, after `asker` asked the person.
///
/// # Errors
/// [`Error`] when the Mac has no engine of the user, a program is missing, or a command fails.
pub fn on(program: &Path, uid: u32, home: &Path, asker: Asker) -> Result<Done, Error> {
    if uid == 0 {
        return Err(Error::Root);
    }
    let folder = program.parent().unwrap_or(Path::new("/"));
    let there = [PROGRAM_NAME, SETTINGS_NAME].map(|name| (name, folder.join(name).is_file()));
    let missing = there.iter().find(|(_, is_there)| !is_there);
    let user = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .ok_or(Error::User)?;
    let folders = Folders::of(home);
    let text = plist_text(&user.name, &folders).ok_or(Error::User)?;
    if is_on() {
        return if missing.is_some() || !is_for(&user.name) {
            Ok(Done::NotNeeded)
        } else {
            update(folder, &text, asker)
        };
    }
    if let Some((name, _)) = missing {
        return Err(Error::NotBeside((*name).to_owned()));
    }
    folders.control_socket().ok_or(Error::SocketPath)?;
    let (found, docker, installs) = docker_steps((&user.name, uid), home)?;
    prepare(&folders, uid)?;
    let plist = source_file(&text).map_err(Error::Temporary)?;
    let mut steps = staged_steps(&sources(folder, plist.path())?)?;
    steps.extend(docker);
    steps.extend(on_steps(&found, uid));
    let first = if installs {
        "This Mac has no Docker. Anima installs Docker Desktop from docker.com (above 600 MB) and accepts the Docker Subscription Service Agreement for you: https://www.docker.com/legal/docker-subscription-service-agreement/. Docker Desktop is free for personal use and for a small business; a larger one needs a paid subscription.\n"
    } else {
        ""
    };
    let heading = format!(
        "{first}Manage applications lets the hub install and change applications on the Docker engine of this user ({}). On an engine of a user, the rules protect against the hub, not against a different program of this user. The applications program runs as user {uid}. It needs these commands as root:",
        found.socket.display()
    );
    let question = match asker {
        Asker::Setup => QUESTION_SETUP,
        Asker::Terminal | Asker::Dialog => QUESTION_ON.into(),
    };
    let done = asked_run(asker, &steps, (&heading, question), installs)?;
    if installs && done == Done::Changed {
        open_at_login(home).map_err(Error::Folder)?;
    }
    Ok(done)
}

/// Whether the installed launch daemon runs as the user `name`: a different user of this Mac does
/// not change it.
fn is_for(name: &str) -> bool {
    let user = format!("<string>{name}</string>");
    fs::read_to_string(PLIST).is_ok_and(|text| {
        text.split_once("<key>UserName</key>")
            .is_some_and(|(_, after)| after.trim_start().starts_with(&user))
    })
}

/// Replaces the programs that root installed and the launch daemon with the text `plist` when the
/// ones in `folder` are different, and keeps the settings.
fn update(folder: &Path, plist: &str, asker: Asker) -> Result<Done, Error> {
    let plist = source_file(plist).map_err(Error::Temporary)?;
    let sources = sources(folder, plist.path())?;
    let installed = [PROGRAM, SETTINGS_PROGRAM, PLIST];
    if !sources
        .iter()
        .zip(installed)
        .any(|(source, installed)| source.differs_from(Path::new(installed)))
    {
        return Ok(Done::NotNeeded);
    }
    let mut steps = staged_steps(&sources)?;
    steps.extend(update_steps());
    let heading = "The hosting programs beside this daemon are not the ones that run. The update replaces them and starts the applications program again. The settings stay, and the applications keep running. It needs these commands as root:";
    asked_run(asker, &steps, (heading, QUESTION_UPDATE), false)
}

/// The files that root copies: the programs in `folder`, and the text of the launch daemon.
fn sources(folder: &Path, plist: &Path) -> Result<[Source; 3], Error> {
    let read = |name, path: &Path| Source::read(name, path).map_err(Error::Temporary);
    Ok([
        read(PROGRAM_NAME, &folder.join(PROGRAM_NAME))?,
        read(SETTINGS_NAME, &folder.join(SETTINGS_NAME))?,
        read(STAGED_PLIST, plist)?,
    ])
}

/// The first commands: root copies `sources` and checks the copies, also their signature when this
/// daemon has one.
fn staged_steps(sources: &[Source]) -> Result<Vec<Step>, Error> {
    let mut steps = vec![helpers_step()];
    steps.extend(MAC.steps(sources));
    let expected = Expected::of_this_daemon().map_err(|_| Error::Signature)?;
    if let Program::SignedBy(team) = expected.program {
        steps.extend(signature_steps(&team.requirement()));
    }
    Ok(steps)
}

/// Sets "Manage applications" off for the user with the home folder `home`, after `asker` asked
/// the person. The record of the pair of a hub goes, so that a new "on" pairs again.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off(home: &Path, asker: Asker) -> Result<Done, Error> {
    if !is_on() {
        return Ok(Done::NotNeeded);
    }
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands as root:";
    let done = asked_run(asker, &off_steps(), (heading, QUESTION_OFF.into()), false)?;
    if done == Done::Changed {
        remove_pair(&Folders::of(home))?;
    }
    Ok(done)
}

/// Runs `steps` in one root shell after `asker` asked the person. `installs`: they install Docker
/// Desktop, so they take longer and leave files to remove.
fn asked_run(
    asker: Asker,
    steps: &[Step],
    (heading, question): (&str, Question<'_>),
    installs: bool,
) -> Result<Done, Error> {
    let mut clean = vec![MAC.clean_step()];
    let mut deadline = DEADLINE;
    if installs {
        clean.extend(docker::clean_steps());
        deadline = DOCKER_DEADLINE;
    }
    let script = root_shell::script(steps, &clean);
    if asker == Asker::Dialog {
        return as_root(&script, installs, deadline);
    }
    if !io::stdin().is_terminal() {
        return Ok(Done::NoTerminal);
    }
    root_shell::show(heading, steps);
    if !root_shell::agreed(question) {
        return Ok(Done::Declined);
    }
    if root_shell::run(script, false, deadline).map_err(Error::Run)? {
        Ok(Done::Changed)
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
    let done = turn(true, Asker::Setup)?;
    match done {
        Done::NoTerminal => {}
        Done::Declined => eprintln!(
            "This Mac does not host applications. Set it on later with `anima-daemon applications on`."
        ),
        Done::Changed | Done::NotNeeded => eprintln!("{}", said(true, &done)),
    }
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

fn turn(turn_on: bool, asker: Asker) -> Result<Done, Error> {
    let uid = crate::config::private_file::running_user().map_err(Error::Temporary)?;
    let home = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .ok_or(Error::User)?
        .dir;
    if !turn_on {
        return off(&home, asker);
    }
    let program = std::env::current_exe().map_err(Error::Temporary)?;
    on(
        &program.canonicalize().unwrap_or(program),
        uid,
        &home,
        asker,
    )
}
