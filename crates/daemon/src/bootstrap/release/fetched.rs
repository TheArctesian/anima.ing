//! The folder of a fetched release. Root makes it empty and gives it to the account of the daemon,
//! starts this program again (`anima-daemon bootstrap-fetch`), which takes on that account by
//! itself before it does anything else (`account.rs`), and reads only the exit status of that
//! process, which it stops after a deadline. Root then checks the files as it checks a folder of
//! the operator (ROL-010), and removes the folder at the end. Thus the code that speaks to the
//! network, and that holds the token, never runs as root, and root never reads the token.

use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use daemon_core::wire::UpdateRequest;
use release_record::Version;
use reqwest::Url;

use super::account::{self, Account};
use super::fetch::{self, FetchError, Source};
use crate::bootstrap::layout::Paths;
use crate::config::home::{HOME_VARIABLE, Home};

/// The first argument of the fetch process.
pub const FETCH_COMMAND: &str = "bootstrap-fetch";

/// The program that runs as the account: this same program, by the link of the kernel, so the
/// account needs no access to the folder that holds it (often `/root`).
const THIS_PROGRAM: &str = "/proc/self/exe";

/// The text of `source` on the command line of the fetch process.
const FROM_HUB: &str = "hub";

/// The one target of a daemon release on Linux (OD-ROL-8).
const TARGET: &str = "linux-x86_64";

/// The longest time of a fetch. Root holds the lock of the bootstrap meanwhile, and the account can
/// stop its process (`SIGSTOP`), so root stops it after this time.
pub const FETCH_DEADLINE: Duration = Duration::from_mins(15);

/// How often root looks whether the fetch process ended.
const POLL: Duration = Duration::from_millis(200);

/// Root: fetches `version` from `source` into the folder `paths.fetched`, as `account` with the
/// daemon's folder `paths.home`.
///
/// # Errors
/// [`FetchError`] from the exit status of the fetch process; `Write` when the folder cannot be made.
pub fn as_account(
    source: &Source,
    version: Version,
    account: Account,
    paths: &Paths,
) -> Result<(), FetchError> {
    let (home, folder) = (&paths.home, &paths.fetched);
    empty_for(folder, account).map_err(|_| FetchError::Write)?;
    let from = match source {
        Source::Hub => FROM_HUB.to_owned(),
        Source::ReleaseHost(base) => base.to_string(),
    };
    let mut process = Command::new(THIS_PROGRAM)
        .arg(FETCH_COMMAND)
        .arg(account.uid.to_string())
        .arg(account.gid.to_string())
        .arg(std::process::id().to_string())
        .arg(from)
        .arg(version.to_string())
        .arg(folder)
        .env_clear()
        .env(HOME_VARIABLE, home)
        .env("PATH", "/usr/sbin:/usr/bin")
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FetchError::Write)?;
    let status = wait_within(&mut process, FETCH_DEADLINE, POLL)
        .map_err(|_| FetchError::Network)?
        .ok_or(FetchError::Late)?;
    match status.code() {
        Some(0) => Ok(()),
        Some(code) => Err(FetchError::of_status(code)),
        None => Err(FetchError::Network),
    }
}

/// The exit status of `process`, or `None` after it was stopped at `deadline` (`SIGKILL` also ends a
/// stopped process).
///
/// # Errors
/// The error of the wait.
pub fn wait_within(
    process: &mut Child,
    deadline: Duration,
    poll: Duration,
) -> std::io::Result<Option<ExitStatus>> {
    let end = Instant::now() + deadline;
    loop {
        if let Some(status) = process.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= end {
            let _ = process.kill();
            process.wait()?;
            return Ok(None);
        }
        std::thread::sleep(poll);
    }
}

/// Removes `folder` and what it holds; a link at its place is removed, never followed.
pub fn remove(folder: &Path) {
    match std::fs::symlink_metadata(folder) {
        Ok(found) if found.is_dir() => {
            let _ = std::fs::remove_dir_all(folder);
        }
        Ok(_) => {
            let _ = std::fs::remove_file(folder);
        }
        Err(_) => {}
    }
}

fn empty_for(folder: &Path, account: Account) -> std::io::Result<()> {
    remove(folder);
    std::fs::DirBuilder::new().mode(0o700).create(folder)?;
    std::os::unix::fs::chown(folder, Some(account.uid), Some(account.gid))
}

/// The fetch process: `bootstrap-fetch <uid> <gid> <root pid> <hub | base address> <version>
/// <folder>`. It takes on the account first, then fetches. Gives the exit status; it writes nothing
/// to its output.
#[must_use]
pub fn child(args: &[String]) -> i32 {
    let [uid, gid, root, from, version, folder] = args else {
        return FetchError::Network.status();
    };
    let (Ok(uid), Ok(gid), Ok(root)) = (uid.parse(), gid.parse(), root.parse()) else {
        return FetchError::Network.status();
    };
    if account::take_on(Account { uid, gid }, root).is_err() {
        return FetchError::Write.status();
    }
    let source = if from == FROM_HUB {
        Source::Hub
    } else {
        match Url::parse(from) {
            Ok(base) => Source::ReleaseHost(base),
            Err(_) => return FetchError::Network.status(),
        }
    };
    let Ok(home) = Home::locate(|name| std::env::var(name).ok(), false) else {
        return FetchError::NotEnrolled.status();
    };
    let asked = UpdateRequest {
        version: version.clone(),
        target: TARGET.to_owned(),
    };
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return FetchError::Network.status();
    };
    match runtime.block_on(fetch::fetch(&source, &home, &asked, Path::new(folder))) {
        Ok(()) => 0,
        Err(error) => error.status(),
    }
}
