//! The I/O of `anima-daemon jobs on` and `off`: the facts of the machine, the check that the jobs
//! program is a file of root, and the run of the fixed commands of [`super::on_steps`] and [`super::off_steps`] after
//! the question in the terminal.

use std::io::{self, IsTerminal as _};
use std::net::{IpAddr, ToSocketAddrs as _};
use std::path::Path;

use super::{
    Account, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, Setup, UNIT_FILE, free_range, has_range,
    off_steps, on_steps, uid_in,
};
use crate::config::{home::Home, origin::Reach};
use crate::units::applications::{Accepted, accepted};
use crate::units::folders::{FolderError, check_binary};
use crate::units::launcher::elevation;
use crate::units::launcher::offer::{Offer, OfferError, confirmed_run};
use crate::units::plan::Target;
use crate::units::plan::{ACCOUNT, SYSTEM_HOME, SYSTEM_UNIT_FILE};
use crate::units::trust::Installer;
use anima_jobs::unit::setup::PODMAN;
use daemon_core::work::socket::USER;

/// The programs of rootless containers that each job needs.
const CONTAINER_PROGRAMS: [&str; 4] = [
    PODMAN,
    "/usr/bin/slirp4netns",
    "/usr/bin/newuidmap",
    "/usr/bin/newgidmap",
];

/// Why the jobs did not change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0} was not found: install podman, slirp4netns and uidmap")]
    NoContainers(&'static str),
    #[error("{PROGRAM_NAME} is not a file beside the daemon program")]
    NotBeside,
    #[error(
        "root runs {PROGRAM_NAME} in the admin step, so it and each folder above it must be of root and not writable by others; install the programs of Anima in a folder of root, such as /usr/local/bin: {0}"
    )]
    NotOfRoot(FolderError),
    #[error("run this command as the person whose daemon takes the jobs, not as root")]
    Root,
    #[error(
        "the hub of this daemon could not be read or found; enrol the daemon first. For a daemon of the system account, run this command with sudo"
    )]
    NoHub,
    #[error("the user {0} is not in /etc/passwd")]
    NoAccount(&'static str),
    #[error("no free range of subordinate IDs is left for the user of the jobs")]
    NoRange,
    #[error("a file of the system could not be read: {0}")]
    System(io::Error),
    #[error(transparent)]
    Admin(#[from] OfferError),
}

/// Sets the jobs on for the daemon of `home` with the program beside `program`, after the
/// question in the terminal.
///
/// # Errors
/// [`Error`] when a program is missing, the hub is not known, or a command fails.
pub fn on(program: &Path, uid: u32, home: &Home) -> Result<Offer, Error> {
    if exists(UNIT_FILE) {
        return Ok(Offer::NotNeeded);
    }
    if let Some(missing) = CONTAINER_PROGRAMS.into_iter().find(|path| !exists(path)) {
        return Err(Error::NoContainers(missing));
    }
    let jobs = program_of_root(program)?;
    let system = read_system("/etc/passwd")?;
    let (daemon_uid, config) = match accepted(uid, exists(SYSTEM_UNIT_FILE)).ok_or(Error::Root)? {
        Accepted::SystemAccount => (
            uid_in(&system, ACCOUNT).ok_or(Error::NoAccount(ACCOUNT))?,
            Path::new(SYSTEM_HOME).join("daemon.json"),
        ),
        Accepted::Person(uid) => (uid, home.dir().join("daemon.json")),
    };
    let hub = hub_addresses(&config)?;
    let account = account(&system)?;
    let setup = Setup {
        program: &jobs,
        daemon_uid,
        hub: &hub,
    };
    let heading = format!(
        "Jobs run builds and runners of the hub in rootless containers, as the system user {USER}, for the daemon of user {daemon_uid} only. While they are on, they keep up to the disk limit of the machine, at most three quarters of the free space, on the disk. They need these commands:"
    );
    let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
        return Ok(Offer::NoTerminal);
    };
    let steps = on_steps(elevation, &setup, account);
    Ok(confirmed_run(elevation, &steps, (&heading, QUESTION_ON))?)
}

/// Sets the jobs off, after the question in the terminal.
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
    let heading = "Jobs off stops each job, removes its container and the folder of the jobs, and removes the jobs program. The user of the jobs stays. It needs these commands:";
    Ok(confirmed_run(
        elevation,
        &off_steps(elevation),
        (heading, QUESTION_OFF),
    )?)
}

/// Sets the jobs on or off for the user that runs this program, and says the result on standard
/// error.
///
/// # Errors
/// As [`on`] and [`off`].
pub fn turn_and_say(turn_on: bool, home: &Home) -> Result<(), Error> {
    let uid = crate::config::private_file::running_user().map_err(Error::System)?;
    let done = if turn_on {
        let program = std::env::current_exe().map_err(Error::System)?;
        on(&program.canonicalize().unwrap_or(program), uid, home)?
    } else {
        off(uid)?
    };
    eprintln!("{}", said(turn_on, &done));
    Ok(())
}

fn said(turned_on: bool, offer: &Offer) -> &'static str {
    match (turned_on, offer) {
        (true, Offer::NotNeeded) => "Jobs are already on.",
        (true, Offer::Done) => {
            "Jobs are on. The machine takes jobs while work is on and a list of repositories is set (`anima-daemon work repositories`)."
        }
        (false, Offer::NotNeeded) => "Jobs are already off.",
        (false, Offer::Done) => "Jobs are off.",
        (_, Offer::Declined) => "Nothing changed.",
        (_, Offer::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}

/// The addresses of the enrolled hub, which the network rule of the jobs denies (PRO-064).
fn hub_addresses(config: &Path) -> Result<Vec<IpAddr>, Error> {
    let bytes = std::fs::read(config).map_err(|_| Error::NoHub)?;
    let config = crate::config::Config::parse(&bytes).map_err(|_| Error::NoHub)?;
    let Reach::Https(url) = config.hub.reach() else {
        return Err(Error::NoHub);
    };
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return Err(Error::NoHub);
    };
    let mut found: Vec<IpAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|_| Error::NoHub)?
        .map(|address| address.ip())
        .collect();
    found.sort_unstable();
    found.dedup();
    if found.is_empty() {
        return Err(Error::NoHub);
    }
    Ok(found)
}

/// The jobs program beside the daemon program, which root installs and runs: a plain file, never
/// a link, in the real folder of the daemon program; the file and each folder above it are of root
/// and no one else can write them, so that no program of the person can change it before root
/// copies it (SF-NEW-jobsadmin).
fn program_of_root(program: &Path) -> Result<std::path::PathBuf, Error> {
    let folder = program
        .parent()
        .unwrap_or(Path::new("/"))
        .canonicalize()
        .map_err(Error::System)?;
    let jobs = folder.join(PROGRAM_NAME);
    let plain = std::fs::symlink_metadata(&jobs).map_err(|_| Error::NotBeside)?;
    if !plain.file_type().is_file() {
        return Err(Error::NotBeside);
    }
    let root = Installer {
        target: Target::System,
        uid: 0,
        private_group: None,
    };
    check_binary(&jobs, root).map_err(Error::NotOfRoot)?;
    Ok(jobs)
}

fn account(passwd: &str) -> Result<Account, Error> {
    let users = read_ranges("/etc/subuid")?;
    let groups = read_ranges("/etc/subgid")?;
    let range = if has_range(&users, USER) && has_range(&groups, USER) {
        None
    } else {
        Some(free_range(&users, &groups).ok_or(Error::NoRange)?)
    };
    Ok(Account {
        exists: uid_in(passwd, USER).is_some(),
        range,
    })
}

fn read_system(path: &str) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(Error::System)
}

/// The text of `/etc/subuid` or `/etc/subgid`; empty when the file is not there, and an error when
/// it cannot be read, so that a new range never overlaps one that the step did not see (PRO-065).
fn read_ranges(path: &str) -> Result<String, Error> {
    match std::fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        read => read.map_err(Error::System),
    }
}

fn exists(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}
