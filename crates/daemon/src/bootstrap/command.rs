//! `anima-daemon bootstrap --version <version> [--from <folder>] [--plan]`: the edge of the
//! bootstrap. It reads the arguments, the account and the user units of this machine, holds the
//! lock, and says the outcome in one line on standard error.

use std::path::PathBuf;

use release_record::{Target, Version};

use super::files;
use super::layout::{ACCOUNT, Paths};
use super::machine::Systemd;
use super::release::{ReleaseFolder, trusted_key};
use super::run::{Bootstrap, Outcome};
use super::setup;

pub const USAGE: &str = "usage: anima-daemon bootstrap --version <version> [--from <folder>] [--plan]   (Linux, as root)";

/// What the operator asked for.
#[derive(Debug, PartialEq, Eq)]
pub struct Asked {
    pub version: Version,
    /// The release folder; the folder of this program when none is given.
    pub from: Option<PathBuf>,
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
            "--from" if from.is_none() => from = Some(PathBuf::from(args.next()?)),
            "--plan" if !plan => plan = true,
            _ => return None,
        }
    }
    Some(Asked {
        version: version?,
        from,
        plan,
    })
}

/// `anima-daemon bootstrap`: runs the bootstrap and ends the process. Each other command line
/// returns at once.
pub fn dispatch() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("bootstrap") {
        return;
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
    let key = trusted_key().ok_or("the release key of this program does not read")?;
    let passwd = std::fs::read_to_string("/etc/passwd").map_err(|error| error.to_string())?;
    let account = setup::account_uid(&passwd, ACCOUNT)
        .ok_or_else(|| setup::HomeError::NoAccount.to_string())?;
    let folder = match &asked.from {
        Some(folder) => folder.clone(),
        None => std::env::current_exe()
            .ok()
            .and_then(|program| program.parent().map(PathBuf::from))
            .ok_or("give the release folder with --from")?,
    };
    let folder = folder
        .canonicalize()
        .map_err(|error| format!("{}: {error}", folder.display()))?;
    let paths = Paths::system();
    let _lock = if asked.plan {
        None
    } else {
        Some(lock(&paths)?)
    };
    let run = Bootstrap {
        paths,
        key,
        target: Target::LinuxX8664,
        release: ReleaseFolder {
            folder,
            version: asked.version,
        },
        account,
        user_units: user_units(&passwd),
    };
    let outcome = run
        .run(&mut Systemd::new(), asked.plan)
        .map_err(|error| error.to_string())?;
    said(&outcome, asked.version)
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
        .map(|home| PathBuf::from(home).join(".config/systemd/user/anima-daemon.service"))
        .filter(|unit| files::open_plain(unit, 64 * 1024).is_ok())
        .collect()
}
