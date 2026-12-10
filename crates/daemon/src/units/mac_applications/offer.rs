//! The I/O of `anima-daemon applications on` and `off` on a Mac: the facts of the machine, the
//! folders of the user, the private temporary file, and the run of the fixed commands of
//! [`super::on_steps`] and [`super::off_steps`] as root, after the question in the terminal or
//! after the password in the window of the system. The page of the desktop application gets one
//! fixed word; an error goes to standard error only (LOG-007).

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::{
    DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, OpenOptionsExt as _,
};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::{
    Folders, PLIST, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, SETTINGS_NAME, Sources, apple_script,
    engine, off_steps, on_steps, plist_text, script, through_sudo,
};
use crate::hub::peer::{Expected, Program};
use crate::units::native_jobs::offer::{self as admin, Done, confirmed_run};
use crate::units::step::Step;

/// How long the window of the system and the commands as root may take.
const ADMIN_DEADLINE: Duration = Duration::from_secs(300);
const OSASCRIPT: &str = "/usr/bin/osascript";
const POLL: Duration = Duration::from_millis(100);
/// The answer of `osascript` when the person closes the window of the password.
const CANCELED: &str = "(-128)";

/// Why "Manage applications" did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no Docker engine of this user: start Docker Desktop, then run this command again")]
    NoEngine,
    #[error("the Docker programs were not found: install Docker Desktop")]
    NoDockerPrograms,
    #[error("{0} is not beside the daemon program")]
    NotBeside(String),
    #[error("run this command as the person who owns the Docker engine, not as root")]
    Root,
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
    let exists = |path: &str| Path::new(path).is_file();
    let found = engine(home, |socket| is_engine_of(socket, uid), exists).ok_or_else(|| {
        if engine(home, |_| true, exists).is_some() {
            Error::NoEngine
        } else {
            Error::NoDockerPrograms
        }
    })?;
    let folders = Folders::of(home);
    folders.control_socket().ok_or(Error::SocketPath)?;
    let user = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .ok_or(Error::User)?;
    let plist = plist_text(&user.name, &folders).ok_or(Error::User)?;
    prepare(&folders, uid)?;
    let plist = private_file(&plist)?;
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
    let steps = on_steps(&sources, &found, uid, requirement.as_deref());
    let heading = format!(
        "Manage applications lets the hub install and change applications on the Docker engine of this user ({}). On an engine of a user, the rules protect against the hub, not against a different program of this user. The applications program runs as user {uid}. It needs these commands:",
        found.socket.display()
    );
    asked_run(asker, steps, (&heading, QUESTION_ON))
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
    let done = asked_run(asker, off_steps(), (heading, QUESTION_OFF))?;
    if done == Done::Changed {
        remove_pair(&Folders::of(home))?;
    }
    Ok(done)
}

fn asked_run(asker: Asker, steps: Vec<Step>, words: (&str, &str)) -> Result<Done, Error> {
    match asker {
        Asker::Terminal => Ok(confirmed_run(&through_sudo(steps), words)?),
        Asker::Dialog => as_root(&steps),
    }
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

fn private_file(text: &str) -> Result<tempfile::NamedTempFile, Error> {
    let mut file = tempfile::NamedTempFile::new().map_err(Error::Temporary)?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.flush())
        .map_err(Error::Temporary)?;
    Ok(file)
}

/// Runs `steps` in one root shell after the password in the window of the system.
fn as_root(steps: &[Step]) -> Result<Done, Error> {
    let mut errors = tempfile::tempfile().map_err(Error::Temporary)?;
    let mut child = Command::new(OSASCRIPT)
        .args(["-e", &apple_script(&script(steps))])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(errors.try_clone().map_err(Error::Temporary)?)
        .spawn()
        .map_err(Error::Temporary)?;
    let succeeded = wait(&mut child)?;
    if succeeded {
        return Ok(Done::Changed);
    }
    let mut said = String::new();
    io::Seek::rewind(&mut errors).map_err(Error::Temporary)?;
    errors
        .take(4096)
        .read_to_string(&mut said)
        .map_err(Error::Temporary)?;
    if said.contains(CANCELED) {
        Ok(Done::Declined)
    } else {
        Err(Error::Failed)
    }
}

fn wait(child: &mut Child) -> Result<bool, Error> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) if started.elapsed() < ADMIN_DEADLINE => std::thread::sleep(POLL),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::TimedOut);
            }
            Err(error) => return Err(Error::Temporary(error)),
        }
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

fn turn(turn_on: bool, asker: Asker) -> Result<Done, Error> {
    let uid = crate::config::private_file::running_user().map_err(Error::Temporary)?;
    let home = home_folder(uid)?;
    if turn_on {
        let program = std::env::current_exe().map_err(Error::Temporary)?;
        on(
            &program.canonicalize().unwrap_or(program),
            uid,
            &home,
            asker,
        )
    } else {
        off(&home, asker)
    }
}

fn home_folder(uid: u32) -> Result<PathBuf, Error> {
    nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .map(|user| user.dir)
        .ok_or(Error::User)
}

/// The word of the desktop application for each result of [`on`] or [`off`].
const fn answer(turned_on: bool, done: &Done) -> &'static str {
    match (turned_on, done) {
        (true, Done::Changed) => "on",
        (false, Done::Changed) => "off",
        (true, Done::NotNeeded) => "already-on",
        (false, Done::NotNeeded) => "already-off",
        (_, Done::Declined) => "declined",
        (_, Done::NoTerminal) => "failed",
    }
}

/// The word of the desktop application for each [`Error`].
const fn error_word(error: &Error) -> &'static str {
    match error {
        Error::NoEngine => "no-engine",
        Error::NoDockerPrograms => "no-docker",
        Error::NotBeside(_) => "not-beside",
        Error::Root => "root",
        Error::TimedOut => "timed-out",
        Error::SocketPath
        | Error::User
        | Error::Signature
        | Error::Folder(_)
        | Error::Temporary(_)
        | Error::Admin(_)
        | Error::Failed => "failed",
    }
}

/// The line on standard error for each result of [`on`] or [`off`].
const fn said(turned_on: bool, done: &Done) -> &'static str {
    match (turned_on, done) {
        (true, Done::NotNeeded) => "Manage applications is already on.",
        (true, Done::Changed) => {
            "Manage applications is on. The applications program runs as this user with the Docker engine of this user."
        }
        (false, Done::NotNeeded) => "Manage applications is already off.",
        (false, Done::Changed) => {
            "Manage applications is off. The applications that Anima installed keep running."
        }
        (_, Done::Declined) => "Nothing changed.",
        (_, Done::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}
