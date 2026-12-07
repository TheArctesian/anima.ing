//! The clean-up of the build user (PRO-023, PRO-066, PRO-068), at each end of a job and before
//! each claim, also after a stop of each program, a `kill -9` or a power cut: each process of the
//! build user ends, each job folder goes, and the home folder and the temporary folders of the
//! build user are made empty again.

use std::{
    fs::{self, DirBuilder},
    io,
    os::unix::fs::{DirBuilderExt as _, MetadataExt as _},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use daemon_core::work::native::{HOME, JOBS};
use rustix::fs::{AtFlags, CWD, chownat};
use tokio::process::Command;

use super::{Context, user::BuildUser};

/// How many times the end of the processes is sent before the clean-up fails.
const END_TRIES: u32 = 20;

/// The wait between two ends of the processes.
const END_WAIT: Duration = Duration::from_millis(250);

/// The longest run of one command of the clean-up.
const COMMAND_WAIT: Duration = Duration::from_secs(60);

const PGREP: &str = "/usr/bin/pgrep";
const LAUNCHCTL: &str = "/bin/launchctl";
const CHFLAGS: &str = "/usr/bin/chflags";
const GETCONF: &str = "/usr/bin/getconf";

/// The parent of the temporary folders of each user of a Mac.
const USER_FOLDERS: &str = "/private/var/folders/";

/// Runs `command` with no input and no output; true when it ran and succeeded.
async fn succeeds(mut command: Command) -> Option<bool> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let status = tokio::time::timeout(COMMAND_WAIT, command.status())
        .await
        .ok()?
        .ok()?;
    Some(status.success())
}

/// Whether a process of the build user runs; `None` when the check cannot run.
async fn has_processes(user: BuildUser) -> Option<bool> {
    let mut check = Command::new(PGREP);
    check.args(["-U", &user.uid.to_string()]);
    succeeds(check).await
}

/// Ends each process of the build user: launchd first takes out each job of the domain of that
/// user, also a job with no process now that would start later, and then a process of that user
/// sends KILL to each process that it may signal, which are the processes of that user, until none
/// is left. True when none is left.
pub async fn end_processes(context: &Context) -> bool {
    let user = context.user;
    let mut bootout = Command::new(LAUNCHCTL);
    bootout.args(["bootout", &format!("user/{}", user.uid)]);
    let _ = succeeds(bootout).await;
    for _ in 0..END_TRIES {
        match has_processes(user).await {
            Some(false) => return true,
            Some(true) => {}
            None => return false,
        }
        let mut end = user.command(&context.program.to_string_lossy());
        end.arg("end");
        let _ = succeeds(Command::from(end)).await;
        tokio::time::sleep(END_WAIT).await;
    }
    false
}

/// Removes a file or a folder of the build user, as root. A link is removed, never followed. A
/// flag that the build user set to keep a file is taken off first.
pub async fn remove(path: &Path) -> bool {
    if remove_now(path.to_path_buf()).await {
        return true;
    }
    let mut flags = Command::new(CHFLAGS);
    flags.args(["-R", "-P", "nouchg,nouappnd"]).arg(path);
    let _ = succeeds(flags).await;
    remove_now(path.to_path_buf()).await
}

async fn remove_now(path: PathBuf) -> bool {
    tokio::task::spawn_blocking(move || match fs::symlink_metadata(&path) {
        Err(error) => error.kind() == io::ErrorKind::NotFound,
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(&path).is_ok(),
        Ok(_) => fs::remove_file(&path).is_ok(),
    })
    .await
    .unwrap_or(false)
}

/// Gives each file and folder below `path`, and `path`, to the build user. A link is changed
/// itself, never followed. The folder of the top changes last: until then it is a folder of root
/// that only root can open, so that no process of the build user can put a link in its place.
///
/// # Errors
/// When one owner cannot be changed.
pub fn give(path: &Path, user: BuildUser) -> io::Result<()> {
    let uid = rustix::fs::Uid::from_raw(user.uid);
    let gid = rustix::fs::Gid::from_raw(user.gid);
    let mut found = Vec::new();
    let mut open = vec![path.to_path_buf()];
    while let Some(entry) = open.pop() {
        if fs::symlink_metadata(&entry)?.is_dir() {
            for child in fs::read_dir(&entry)? {
                open.push(child?.path());
            }
        }
        found.push(entry);
    }
    for entry in found.iter().rev() {
        chownat(CWD, entry, Some(uid), Some(gid), AtFlags::SYMLINK_NOFOLLOW)?;
    }
    Ok(())
}

/// Makes the home folder of the build user empty again (PRO-068).
pub async fn reset_home(user: BuildUser) -> bool {
    let home = Path::new(HOME);
    remove(home).await
        && DirBuilder::new().mode(0o700).create(home).is_ok()
        && give(home, user).is_ok()
}

/// The temporary folders of the build user that macOS gives it below `/private/var/folders`;
/// `None` when one cannot be found or is not a folder of the build user.
#[must_use]
pub fn user_folders(context: &Context) -> Option<Vec<PathBuf>> {
    ["DARWIN_USER_TEMP_DIR", "DARWIN_USER_CACHE_DIR"]
        .into_iter()
        .map(|name| {
            let mut ask = context.user.command(GETCONF);
            let output = ask.arg(name).stderr(Stdio::null()).output().ok()?;
            if !output.status.success() {
                return None;
            }
            let text = String::from_utf8(output.stdout).ok()?;
            let path = fs::canonicalize(text.trim()).ok()?;
            let metadata = fs::symlink_metadata(&path).ok()?;
            let holds = path.starts_with(USER_FOLDERS)
                && metadata.is_dir()
                && metadata.uid() == context.user.uid;
            holds.then_some(path)
        })
        .collect()
}

/// Whether `folder` is still a real folder of the build user at its own path, and not a link or a
/// folder that a job put in its place.
fn is_own_folder(folder: &Path, user: BuildUser) -> bool {
    let real = fs::canonicalize(folder).is_ok_and(|real| real == folder);
    real && fs::symlink_metadata(folder)
        .is_ok_and(|metadata| metadata.is_dir() && metadata.uid() == user.uid)
}

/// Removes each thing in `folder`, a folder of the build user, and keeps the folder. The caller
/// ends each process of the build user first; a link or a different folder in place of `folder` is
/// never followed, so that root never removes a thing outside it.
pub async fn empty(folder: &Path, user: BuildUser) -> bool {
    if !is_own_folder(folder, user) {
        return false;
    }
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    let mut clean = true;
    for entry in entries {
        clean &= match entry {
            Ok(entry) => remove(&entry.path()).await,
            Err(_) => false,
        };
    }
    clean
}

/// The job folders below the fixed parent, also of a program that stopped.
#[must_use]
pub fn leftovers() -> Vec<PathBuf> {
    fs::read_dir(JOBS).map_or_else(
        |_| Vec::new(),
        |entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect()
        },
    )
}

/// The clean-up before a claim: true when no process, no job folder and nothing in the home folder
/// or the temporary folders of the build user is left.
pub async fn sweep(context: &Context) -> bool {
    let mut clean = end_processes(context).await;
    for path in leftovers() {
        clean &= remove(&path).await;
    }
    clean &= reset_home(context.user).await;
    match user_folders(context) {
        Some(folders) => {
            for folder in folders {
                clean &= empty(&folder, context.user).await;
            }
        }
        None => clean = false,
    }
    clean && end_processes(context).await
}
