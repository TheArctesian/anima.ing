//! The I/O of `anima-daemon applications on` and `off` on a Mac: the facts of the machine, the
//! folders of the user, the private temporary file, and the run of the fixed commands of
//! [`super::on_steps`] and [`super::off_steps`] as root, after the question in the terminal or
//! after the password in the window of the system. The page of the desktop application gets one
//! fixed word; an error goes to standard error only (LOG-007).

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::{
    DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, OpenOptionsExt as _,
};
use std::path::Path;
use std::process::{Command, Stdio};

use super::{
    DOCKER, Engine, Folders, PLIST, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, QUESTION_SETUP,
    SETTINGS_NAME, Sources, docker, engine, off_steps, on_steps, plist_text,
    root::as_root,
    through_sudo,
    words::{answer, error_word, said},
};
use crate::hub::peer::{Expected, Program};
use crate::units::native_jobs::offer::{self as admin, Done, confirmed_run};
use crate::units::step::{Question, STEP_DEADLINE, Step, run_step, source_file};

/// Why "Manage applications" did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the Docker engine of this user does not run: start it, then run this command again")]
    NoEngine,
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
    #[error(transparent)]
    Admin(#[from] admin::Error),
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
    if is_on() {
        return Ok(Done::NotNeeded);
    }
    let folder = program.parent().unwrap_or(Path::new("/"));
    for name in [PROGRAM_NAME, SETTINGS_NAME] {
        if !folder.join(name).is_file() {
            return Err(Error::NotBeside(name.to_owned()));
        }
    }
    let found = docker_of(home, uid)?;
    let folders = Folders::of(home);
    folders.control_socket().ok_or(Error::SocketPath)?;
    let user = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .ok_or(Error::User)?;
    let plist = plist_text(&user.name, &folders).ok_or(Error::User)?;
    prepare(&folders, uid)?;
    let plist = source_file(&plist).map_err(Error::Temporary)?;
    let requirement = match Expected::of_this_daemon()
        .map_err(|_| Error::Signature)?
        .program
    {
        Program::SignedBy(team) => Some(team.requirement()),
        Program::OfTheUser => None,
    };
    let sources = Sources {
        folder,
        plist: plist.path(),
    };
    let (found, mut steps, installs) = docker_steps(found, (&user.name, uid), home);
    steps.extend(on_steps(&sources, &found, uid, requirement.as_deref()));
    let first = if installs {
        "This Mac has no Docker. Anima installs Docker Desktop from docker.com (above 600 MB) and accepts the Docker Subscription Service Agreement for you: https://www.docker.com/legal/docker-subscription-service-agreement/. Docker Desktop is free for personal use and for a small business; a larger one needs a paid subscription.\n"
    } else {
        ""
    };
    let heading = format!(
        "{first}Manage applications lets the hub install and change applications on the Docker engine of this user ({}). On an engine of a user, the rules protect against the hub, not against a different program of this user. The applications program runs as user {uid}. It needs these commands:",
        found.socket.display()
    );
    let question = match asker {
        Asker::Setup => QUESTION_SETUP,
        Asker::Terminal | Asker::Dialog => QUESTION_ON.into(),
    };
    let done = asked_run(asker, steps, (&heading, question), installs)?;
    if installs && done == Done::Changed {
        open_at_login(home).map_err(Error::Folder)?;
    }
    Ok(done)
}

/// The engine of the user, the commands that install and start it, and whether they install it.
fn docker_steps(found: Docker, (name, uid): (&str, u32), home: &Path) -> (Engine, Vec<Step>, bool) {
    let mut steps = Vec::new();
    let installs = matches!(found, Docker::Missing);
    let found = match found {
        Docker::Runs(found) => found,
        Docker::Stopped | Docker::Missing => docker::desktop(home),
    };
    if installs {
        steps = docker::install_steps(docker::address(apple_silicon()), name);
    }
    if !is_engine_of(&found.socket, uid) {
        steps.extend(docker::start_steps(&found, uid));
    }
    (found, steps, installs)
}

/// The Docker of the user.
enum Docker {
    Runs(Engine),
    /// Docker Desktop is installed and does not run.
    Stopped,
    Missing,
}

fn docker_of(home: &Path, uid: u32) -> Result<Docker, Error> {
    let exists = |path: &str| Path::new(path).is_file();
    if let Some(found) = engine(home, |socket| is_engine_of(socket, uid), exists) {
        return Ok(Docker::Runs(found));
    }
    if Path::new(docker::APPLICATION).is_dir() {
        return Ok(Docker::Stopped);
    }
    if engine(home, |_| true, exists).is_some() {
        return Err(Error::NoEngine);
    }
    if DOCKER.iter().any(|path| exists(path)) {
        return Err(Error::NoDockerPrograms);
    }
    Ok(Docker::Missing)
}

/// Whether the processor is of Apple, also when this program runs translated.
fn apple_silicon() -> bool {
    Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.optional.arm64"])
        .env_clear()
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|answer| answer.stdout.starts_with(b"1"))
}

/// The Docker that Anima installed opens at each login of the user, so that the applications come
/// back after a restart. A Docker that the person installed keeps their choice.
fn open_at_login(home: &Path) -> io::Result<()> {
    let file = docker::login_file(home);
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, docker::LOGIN_TEXT)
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
    let heading = "Manage applications off stops the applications program and removes its settings. The applications that Anima installed keep running. It needs these commands:";
    let done = asked_run(asker, off_steps(), (heading, QUESTION_OFF.into()), false)?;
    if done == Done::Changed {
        remove_pair(&Folders::of(home))?;
    }
    Ok(done)
}

/// `installs`: the steps install Docker Desktop, so they take longer and leave files to remove.
fn asked_run(
    asker: Asker,
    steps: Vec<Step>,
    words: (&str, Question<'_>),
    installs: bool,
) -> Result<Done, Error> {
    if asker == Asker::Dialog {
        return as_root(&steps, installs);
    }
    let done = confirmed_run(&through_sudo(steps), words);
    if installs && done.is_err() {
        for step in through_sudo(docker::clean_steps()) {
            // Only what the failed install left: the first error is the one to say.
            let _ = run_step(&step, STEP_DEADLINE);
        }
    }
    Ok(done?)
}

/// The real socket is a socket of the user `uid`: an engine of a user (Section 6.4.1).
fn is_engine_of(socket: &Path, uid: u32) -> bool {
    fs::canonicalize(socket)
        .and_then(fs::metadata)
        .is_ok_and(|found| found.file_type().is_socket() && found.uid() == uid)
}

/// The folders of the user, private, and an empty client configuration; the old record of the
/// pair of a hub goes (Section 6.4.2). Root writes nothing below the home folder.
fn prepare(folders: &Folders, uid: u32) -> Result<(), Error> {
    for folder in [
        &folders.base,
        &folders.root,
        &folders.client,
        &folders.socket,
    ] {
        private_folder(folder, uid).map_err(Error::Folder)?;
    }
    if let Some(logs) = folders.log.parent() {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(logs)
            .map_err(Error::Folder)?;
    }
    let client = folders.client.join("config.json");
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(&client)
    {
        Ok(mut file) => file.write_all(b"{}\n").map_err(Error::Folder)?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(Error::Folder(error)),
    }
    remove_pair(folders)
}

fn remove_pair(folders: &Folders) -> Result<(), Error> {
    match fs::remove_file(folders.pair()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Error::Folder(error)),
    }
}

/// A folder of `uid` that only `uid` can use; never a link.
fn private_folder(folder: &Path, uid: u32) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(folder) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let found = fs::symlink_metadata(folder)?;
    if !found.is_dir() || found.uid() != uid {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    fs::set_permissions(folder, std::os::unix::fs::PermissionsExt::from_mode(0o700))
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
