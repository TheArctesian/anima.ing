//! The I/O of `anima-daemon jobs on` and `off` on a Mac: the facts of the machine, the private
//! temporary files, and the run of the fixed commands of [`super::on_steps`] and
//! [`super::off_steps`] after the question in the terminal.

use std::io::{self, BufRead as _, IsTerminal as _, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use daemon_core::work::native::BUILD_USER;

use super::{
    PLIST, PLIST_TEXT, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, Sources, account_steps, free_id,
    id_of, off_steps, on_steps, settings_text,
};
use crate::units::step::{Step, run_step};

/// How long one admin command may take: `sudo` waits for a password.
const ADMIN_DEADLINE: Duration = Duration::from_secs(300);

const DSCL: &str = "/usr/bin/dscl";

/// What the admin step did.
#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    /// Native jobs were already on, or already off.
    NotNeeded,
    /// The commands ran and succeeded.
    Changed,
    /// The person answered no.
    Declined,
    /// No terminal could ask the question.
    NoTerminal,
}

/// Why the native jobs did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{PROGRAM_NAME} is not beside the daemon program")]
    NotBeside,
    #[error("run this command as the person whose daemon takes the jobs, not as root")]
    Root,
    #[error("the users and groups of this Mac could not be read")]
    Directory,
    #[error("no free ID from 400 to 499 is left for the build user")]
    NoId,
    #[error("a temporary file: {0}")]
    Temporary(io::Error),
    #[error("{0} did not succeed")]
    Step(String),
    #[error("{0} did not complete: {1}")]
    Run(String, io::Error),
}

/// The text of `dscl . -list <path> <key>`.
fn listed(path: &str, key: &str) -> Result<String, Error> {
    let output = Command::new(DSCL)
        .args([".", "-list", path, key])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|_| Error::Directory)?;
    if !output.status.success() {
        return Err(Error::Directory);
    }
    String::from_utf8(output.stdout).map_err(|_| Error::Directory)
}

fn private_file(text: &str) -> Result<tempfile::NamedTempFile, Error> {
    let mut file = tempfile::NamedTempFile::new().map_err(Error::Temporary)?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.flush())
        .map_err(Error::Temporary)?;
    Ok(file)
}

/// Sets native jobs on for the daemon of the user `uid` with its folder `daemon_home`, with the
/// program beside `program`.
///
/// # Errors
/// [`Error`] when the program is missing, the users cannot be read, or a command fails.
pub fn on(program: &Path, uid: u32, daemon_home: &Path) -> Result<Done, Error> {
    if uid == 0 {
        return Err(Error::Root);
    }
    if Path::new(PLIST).exists() {
        return Ok(Done::NotNeeded);
    }
    let folder = program.parent().unwrap_or(Path::new("/"));
    if !folder.join(PROGRAM_NAME).is_file() {
        return Err(Error::NotBeside);
    }
    let users = listed("/Users", "UniqueID")?;
    let mut steps = Vec::new();
    let id = if let Some(id) = id_of(&users, BUILD_USER) {
        id
    } else {
        let id = free_id(&users, &listed("/Groups", "PrimaryGroupID")?).ok_or(Error::NoId)?;
        steps.extend(account_steps(id));
        id
    };
    let settings = private_file(&settings_text(uid, daemon_home))?;
    let plist = private_file(PLIST_TEXT)?;
    let sources = Sources {
        folder,
        settings: settings.path(),
        plist: plist.path(),
    };
    steps.extend(on_steps(&sources, id));
    let heading = format!(
        "Native jobs run runners of the hub on this Mac as the hidden build user {BUILD_USER}, for the daemon of user {uid} only. They need these commands:"
    );
    confirmed_run(&steps, (&heading, QUESTION_ON))
}

/// Sets native jobs off.
///
/// # Errors
/// [`Error`] when a command fails.
pub fn off() -> Result<Done, Error> {
    if !Path::new(PLIST).exists() {
        return Ok(Done::NotNeeded);
    }
    let heading = "Native jobs off stops each job, removes the folder of the jobs, and removes the jobs program. The build user stays. It needs these commands:";
    let build_user = listed("/Users", "UniqueID")
        .ok()
        .and_then(|users| id_of(&users, BUILD_USER));
    confirmed_run(&off_steps(build_user), (heading, QUESTION_OFF))
}

/// Sets native jobs on or off for the user that runs this program, whose daemon has its folder
/// `daemon_home`, and says the result on standard error.
///
/// # Errors
/// As [`on`] and [`off`].
pub fn turn_and_say(turn_on: bool, daemon_home: &Path) -> Result<(), Error> {
    let uid = rustix::process::getuid().as_raw();
    let done = if turn_on {
        let program = std::env::current_exe().map_err(Error::Temporary)?;
        let home = daemon_home.canonicalize().map_err(Error::Temporary)?;
        on(&program.canonicalize().unwrap_or(program), uid, &home)?
    } else {
        off()?
    };
    eprintln!("{}", said(turn_on, &done));
    Ok(())
}

fn said(turned_on: bool, done: &Done) -> &'static str {
    match (turned_on, done) {
        (true, Done::NotNeeded) => "Native jobs are already on.",
        (true, Done::Changed) => {
            "Native jobs are on. The Mac takes jobs while work is on and a list of repositories is set (`anima-daemon work repositories`)."
        }
        (false, Done::NotNeeded) => "Native jobs are already off.",
        (false, Done::Changed) => "Native jobs are off.",
        (_, Done::Declined) => "Nothing changed.",
        (_, Done::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}

fn shown(step: &Step) -> String {
    std::iter::once(step.program.to_owned())
        .chain(step.args.iter().cloned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shows `heading` and `steps`, asks `question`, and runs them in order. No flag answers the
/// question for a script (R-327).
pub(in crate::units) fn confirmed_run(
    steps: &[Step],
    (heading, question): (&str, &str),
) -> Result<Done, Error> {
    if !io::stdin().is_terminal() {
        return Ok(Done::NoTerminal);
    }
    eprintln!("{heading}");
    for step in steps {
        eprintln!("  {}", shown(step));
    }
    eprint!("{question}");
    let mut line = String::new();
    let read = io::stdin().lock().read_line(&mut line);
    if read.is_err() || !matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        return Ok(Done::Declined);
    }
    for step in steps {
        match run_step(step, ADMIN_DEADLINE) {
            Ok(true) => {}
            Ok(false) if step.may_fail => {}
            Ok(false) => return Err(Error::Step(shown(step))),
            Err(error) => return Err(Error::Run(shown(step), error)),
        }
    }
    Ok(Done::Changed)
}
