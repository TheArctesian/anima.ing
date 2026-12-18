//! The folder of a fetched release. Root makes it empty and gives it to the account of the daemon,
//! starts this program again (`anima-daemon bootstrap-fetch`), which takes on that account by
//! itself before it does anything else (`account.rs`), and reads only the exit status of that
//! process, which it stops after a deadline. Root then checks the files as it checks a folder of
//! the operator (ROL-010), and removes the folder at the end. Thus the code that speaks to the
//! network, and that holds the token, never runs as root, and root never reads the token. The same
//! process runs the legacy program with `--version`, so root never runs a program that the account
//! may have changed, and leaves what it printed in the folder (U11 final pass, B3).

use std::io::Read as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use daemon_core::wire::UpdateRequest;
use release_record::Version;
use reqwest::Url;

use super::account::{self, Account};
use super::fetch::{self, FetchError, Source};
use super::{LEGACY_VERSION_FILE, MAX_LEGACY_VERSION_BYTES};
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

/// The longest time that the legacy program may take to print its version.
const VERSION_DEADLINE: Duration = Duration::from_secs(10);

/// Root: fetches `version` from `source` into the folder `paths.fetched`, as `account` with the
/// daemon's folder `paths.home`, with the version that the legacy program `legacy` prints.
///
/// # Errors
/// [`FetchError`] from the exit status of the fetch process; `Write` when the folder cannot be made.
pub fn as_account(
    (source, version): (&Source, Version),
    legacy: &Path,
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
        .arg(legacy)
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
/// <folder> <legacy program>`. It takes on the account first, then notes the version of the legacy
/// program, then fetches. Gives the exit status; it writes nothing to its output.
#[must_use]
pub fn child(args: &[String]) -> i32 {
    let [uid, gid, root, from, version, folder, legacy] = args else {
        return FetchError::Network.status();
    };
    let (Ok(uid), Ok(gid), Ok(root)) = (uid.parse(), gid.parse(), root.parse()) else {
        return FetchError::Network.status();
    };
    if account::take_on(Account { uid, gid }, root).is_err() {
        return FetchError::Write.status();
    }
    note_legacy_version(Path::new(legacy), Path::new(folder), VERSION_DEADLINE);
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

/// The account: runs the legacy program `program` with `--version`, with no shell, no environment
/// but `PATH`, no input and `deadline`, and keeps at most [`MAX_LEGACY_VERSION_BYTES`] of what it
/// printed in `folder`. A program that fails, does not end in time or cannot be read leaves no
/// file, and root then takes the version as unknown; root parses the bytes as hostile.
pub fn note_legacy_version(program: &Path, folder: &Path, deadline: Duration) {
    let Ok(mut process) = Command::new(program)
        .arg("--version")
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin")
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let ended = wait_within(&mut process, deadline, POLL.min(deadline));
    let Some(mut output) = process.stdout.take() else {
        return;
    };
    // A child of the program can hold the pipe open: the read takes what is there and never
    // waits. Its error only ends the read, and a short text does not parse as a version.
    let mut printed = Vec::new();
    if rustix::fs::fcntl_setfl(&output, rustix::fs::OFlags::NONBLOCK).is_ok() {
        let bound = u64::try_from(MAX_LEGACY_VERSION_BYTES).unwrap_or(u64::MAX);
        let _ = (&mut output).take(bound).read_to_end(&mut printed);
    }
    if !matches!(ended, Ok(Some(status)) if status.success()) || printed.is_empty() {
        return;
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(folder.join(LEGACY_VERSION_FILE));
    // A write that fails leaves no file or a short one, which root reads as hostile, as each file
    // of the folder; a cut version is unknown or lower, never a stricter rule.
    if let Ok(mut file) = file {
        let _ = std::io::Write::write_all(&mut file, &printed);
    }
}
