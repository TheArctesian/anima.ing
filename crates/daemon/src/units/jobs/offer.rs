//! The I/O of `anima-daemon jobs on` and `off`: the facts of the machine, the private temporary
//! files, and the run of the fixed commands of [`super::on_steps`] and [`super::off_steps`] after
//! the question in the terminal.

use std::io::{self, IsTerminal as _, Write as _};
use std::net::{IpAddr, ToSocketAddrs as _};
use std::path::Path;

use super::{
    Account, PODMAN, PROGRAM_NAME, QUESTION_OFF, QUESTION_ON, RESOLVERS_TEXT, Sources, UNIT_FILE,
    UNIT_TEXT, drop_in_text, free_range, has_range, off_steps, on_steps, settings_text, uid_in,
};
use crate::config::{home::Home, origin::Reach};
use crate::units::applications::{Accepted, accepted};
use crate::units::launcher::elevation;
use crate::units::launcher::offer::{Offer, OfferError, confirmed_run};
use crate::units::plan::{ACCOUNT, SYSTEM_HOME, SYSTEM_UNIT_FILE};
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
    #[error("{PROGRAM_NAME} is not beside the daemon program")]
    NotBeside,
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
    #[error("a temporary file: {0}")]
    Temporary(io::Error),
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
    let folder = program.parent().unwrap_or(Path::new("/"));
    if !folder.join(PROGRAM_NAME).is_file() {
        return Err(Error::NotBeside);
    }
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
    let settings = private_file(&settings_text(daemon_uid))?;
    let resolvers = private_file(RESOLVERS_TEXT)?;
    let unit = private_file(UNIT_TEXT)?;
    let drop_in = private_file(&drop_in_text(&hub))?;
    let sources = Sources {
        folder,
        unit: unit.path(),
        drop_in: drop_in.path(),
        settings: settings.path(),
        resolvers: resolvers.path(),
    };
    let heading = format!(
        "Jobs run builds and runners of the hub in rootless containers, as the system user {USER}, for the daemon of user {daemon_uid} only. They need these commands:"
    );
    let Some(elevation) = elevation(uid, io::stdin().is_terminal()) else {
        return Ok(Offer::NoTerminal);
    };
    let steps = on_steps(elevation, &sources, account);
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

fn private_file(text: &str) -> Result<tempfile::NamedTempFile, Error> {
    let mut file = tempfile::NamedTempFile::new().map_err(Error::Temporary)?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.flush())
        .map_err(Error::Temporary)?;
    Ok(file)
}
