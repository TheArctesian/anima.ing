//! `anima-daemon bootstrap --version <version> [--from-release-host | --from <folder>] [--plan]`: the
//! edge of the bootstrap. It reads the arguments, the account and the user units of this machine,
//! holds the lock, has the account of the daemon fetch the release (from the machine's own hub by
//! default), and says the outcome in one line on standard error.

use std::path::{Path, PathBuf};

use release_record::{Target, Version};
use reqwest::Url;

use super::files;
use super::journal::Action;
use super::layout::{ACCOUNT, Paths};
use super::machine::Systemd;
use super::release::ReleaseFolder;
use super::release::fetch::{RELEASE_HOST, Source};
use super::release::fetched::{self, Account, FETCH_COMMAND};
use super::run::{Bootstrap, Outcome};
use super::setup;
use crate::update::ReleaseKeys;

pub const USAGE: &str = "usage: anima-daemon bootstrap --version <version> [--from-release-host | --from <folder>] [--plan]   (Linux, as root)";

/// Where the operator asked the release to come from.
#[derive(Debug, PartialEq, Eq)]
pub enum From {
    /// The machine's own hub, over the routes of K8 Section 8.3 (the default).
    Hub,
    /// The release host; the command prints the SHA-256 of the program for the operator.
    ReleaseHost,
    /// A folder with the layout of the release host.
    Folder(PathBuf),
}

/// What the operator asked for.
#[derive(Debug, PartialEq, Eq)]
pub struct Asked {
    pub version: Version,
    pub from: From,
    pub plan: bool,
}

/// The arguments after `bootstrap`; `None` for each other form.
#[must_use]
pub fn parse(args: &[String]) -> Option<Asked> {
    let mut version = None;
    let mut from = None;
    let mut plan = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" if version.is_none() => version = Some(args.next()?.parse().ok()?),
            "--from" if from.is_none() => from = Some(From::Folder(PathBuf::from(args.next()?))),
            "--from-release-host" if from.is_none() => from = Some(From::ReleaseHost),
            "--plan" if !plan => plan = true,
            _ => return None,
        }
    }
    Some(Asked {
        version: version?,
        from: from.unwrap_or(From::Hub),
        plan,
    })
}

/// `anima-daemon bootstrap` and its fetch process: runs it and ends the process. Each other
/// command line returns at once.
pub fn dispatch() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(FETCH_COMMAND) => std::process::exit(fetched::child(&args[1..])),
        Some("bootstrap") => {}
        _ => return,
    }
    let Some(asked) = parse(&args[1..]) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let status = match bootstrap(&asked) {
        Ok(line) => {
            eprintln!("anima-daemon bootstrap: {line}");
            0
        }
        Err(line) => {
            eprintln!("anima-daemon bootstrap: {line}");
            1
        }
    };
    std::process::exit(status);
}

fn bootstrap(asked: &Asked) -> Result<String, String> {
    if !rustix::process::getuid().is_root() {
        return Err("run it as root: it writes /etc/systemd/system and /usr/local/lib".to_owned());
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("there is a daemon release only for linux-x86_64".to_owned());
    }
    let keys = ReleaseKeys::built_in().ok_or("the release keys of this program do not read")?;
    let passwd = std::fs::read_to_string("/etc/passwd").map_err(|error| error.to_string())?;
    let (uid, gid) = setup::account_ids(&passwd, ACCOUNT)
        .ok_or_else(|| setup::HomeError::NoAccount.to_string())?;
    let paths = Paths::system();
    let _lock = lock(&paths)?;
    let folder = match &asked.from {
        From::Folder(folder) => folder
            .canonicalize()
            .map_err(|error| format!("{}: {error}", folder.display()))?,
        From::Hub | From::ReleaseHost => paths.fetched.clone(),
    };
    let run = Bootstrap {
        paths,
        keys,
        target: Target::LinuxX8664,
        release: ReleaseFolder {
            folder,
            version: asked.version,
        },
        account: uid,
        user_units: user_units(&passwd),
    };
    let source = match asked.from {
        From::Folder(_) => None,
        From::Hub => Some(Source::Hub),
        From::ReleaseHost => Some(Source::ReleaseHost(
            Url::parse(RELEASE_HOST).map_err(|error| error.to_string())?,
        )),
    };
    let said = match source {
        Some(source) => fetch_then_run(&run, &source, Account { uid, gid }, asked.plan),
        None => run_once(&run, asked.plan),
    };
    fetched::remove(&run.paths.fetched);
    said
}

/// Fetches the release only when the bootstrap would install it, checks it, prints the SHA-256 of
/// a program from the release host, then runs (or only plans).
fn fetch_then_run(
    run: &Bootstrap,
    source: &Source,
    account: Account,
    plan: bool,
) -> Result<String, String> {
    let planned = run
        .run(&mut Systemd::new(), true)
        .map_err(|error| error.to_string())?;
    if !matches!(
        planned,
        Outcome::Planned(Action::Begin { .. } | Action::RollBackFirst)
    ) {
        return run_once(run, plan);
    }
    fetched::as_account(source, run.release.version, account, &run.paths)
        .map_err(|error| error.to_string())?;
    let checked = run
        .release
        .verify(&run.keys, run.target)
        .map_err(|error| error.to_string())?;
    if matches!(source, Source::ReleaseHost(_)) {
        eprintln!(
            "anima-daemon bootstrap: the SHA-256 of {} {} from {RELEASE_HOST} is {}: compare it with the value of the release from a second source",
            checked.file.name, run.release.version, checked.file.sha256
        );
    }
    run_once(run, plan)
}

fn run_once(run: &Bootstrap, plan: bool) -> Result<String, String> {
    let outcome = run
        .run(&mut Systemd::new(), plan)
        .map_err(|error| error.to_string())?;
    said(&outcome, run.release.version)
}

fn said(outcome: &Outcome, version: Version) -> Result<String, String> {
    match outcome {
        Outcome::Kept { dropped } if dropped.is_empty() => Ok(format!(
            "the daemon {version} runs with the second unit; it can update itself"
        )),
        Outcome::Kept { dropped } => Ok(format!(
            "the daemon {version} runs with the second unit; it can update itself. The new unit does not hold these lines of the legacy unit (its copy is in /var/lib/anima-daemon-bootstrap): {}. Put the ones that you need in a drop-in file",
            dropped.join(", ")
        )),
        Outcome::AlreadyDone => {
            Ok("this machine already has the second unit: nothing changed".to_owned())
        }
        Outcome::RolledBack(failure) => Err(format!(
            "{failure}; the legacy daemon runs again and nothing of the daemon's folder changed"
        )),
        Outcome::Planned(action) => Ok(format!("--plan, nothing changed: {action:?}")),
    }
}

/// Holds the lock of the bootstrap's folder for this run, so that two runs never overlap.
fn lock(paths: &Paths) -> Result<std::fs::File, String> {
    files::make_folder(&paths.own, 0o700).map_err(|error| error.to_string())?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths.lock())
        .map_err(|error| error.to_string())?;
    rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .map_err(|_| "another bootstrap runs on this machine".to_owned())?;
    Ok(file)
}

/// The user units of the daemon in the home folder of each account, so that a refusal can name one.
fn user_units(passwd: &str) -> Vec<PathBuf> {
    passwd
        .lines()
        .filter_map(|line| line.split(':').nth(5))
        .map(|home| Path::new(home).join(".config/systemd/user/anima-daemon.service"))
        .filter(|unit| files::open_plain(unit, 64 * 1024).is_ok())
        .collect()
}
