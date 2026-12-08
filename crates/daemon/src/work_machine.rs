//! What the owner of the machine and the daemon keep about the jobs of the work route, in private
//! files of the daemon folder, where no job and not the hub can write (K10 Sections 3 and 9): the
//! list of repositories (R-185, SF-003), the `unclean` flag, and the log of the machine (SF-012).
//! The jobs program runs as a different user, and its unit cannot see the daemon folder; on a Mac
//! each job runs as the build user, which the sandbox profile and the rights of the home folder
//! keep out of the daemon folder (PRO-022).

use std::{
    fs::{self, OpenOptions},
    io::{self, Write as _},
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _},
    path::Path,
};

use daemon_core::work::{permitted::Repositories, record::Entry};

use crate::config::{
    home::{Home, HomeError},
    private_file::{self, PrivateFileError},
};

pub const REPOSITORIES: &str = "work-repositories";
pub const UNCLEAN: &str = "work-unclean";
pub const LOG: &str = "work-log";

/// The most bytes of the list of repositories.
const REPOSITORIES_LIMIT: usize = 64 * 1024;

/// The log moves to `work-log.1` past this size, so it keeps the last two parts.
const LOG_LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum MachineError {
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("{0}")]
    File(#[from] PrivateFileError),
    #[error("{0}")]
    List(#[from] daemon_core::work::permitted::BadLine),
    #[error("the log of the machine: {0}")]
    Log(#[from] io::Error),
}

/// The list of repositories; `None` when the owner set none, and then the machine takes no job
/// (R-185).
///
/// # Errors
/// When the file is not the private file of this user, or is not a list.
pub fn repositories(dir: &Path) -> Result<Option<Repositories>, MachineError> {
    let Some(bytes) = private_file::read_within(&dir.join(REPOSITORIES), REPOSITORIES_LIMIT)?
    else {
        return Ok(None);
    };
    let text = String::from_utf8_lossy(&bytes);
    Ok(Some(Repositories::parse(&text)?))
}

/// `anima-daemon work repositories <owner or owner/name>...` sets the list; with no entry it
/// removes the list. The running daemon reads it before each claim.
///
/// # Errors
/// When an entry is not `owner` or `owner/name`, or the file cannot be written.
pub fn set_repositories_and_say(home: &Home, entries: &[String]) -> Result<(), MachineError> {
    home.ensure()?;
    let path = home.dir().join(REPOSITORIES);
    if entries.is_empty() {
        match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        eprintln!("This machine has no list of repositories, so it takes no job.");
        return Ok(());
    }
    let text = entries.join("\n") + "\n";
    Repositories::parse(&text)?;
    private_file::write(home.dir(), REPOSITORIES, text.as_bytes())?;
    eprintln!("This machine takes jobs of these repositories only:\n{text}");
    Ok(())
}

/// Whether the last clean-up of a job did not delete each thing (K10 Section 9).
#[must_use]
pub fn is_unclean(dir: &Path) -> bool {
    fs::symlink_metadata(dir.join(UNCLEAN)).is_ok()
}

/// Only a clean-up that succeeds, or the owner, sets it back (K10 Section 9).
///
/// # Errors
/// When the flag cannot be written or removed.
pub fn set_unclean(dir: &Path, unclean: bool) -> Result<(), MachineError> {
    if unclean {
        private_file::write(dir, UNCLEAN, b"unclean\n")?;
    } else {
        match fs::remove_file(dir.join(UNCLEAN)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
    }
    Ok(())
}

/// Adds one entry to the log of the machine, before the state `preparing` (SF-012). The entry
/// holds no secret.
///
/// # Errors
/// When the log cannot be written; then the job does not start.
pub fn log(dir: &Path, entry: &Entry) -> Result<(), MachineError> {
    let path = dir.join(LOG);
    if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.size() > LOG_LIMIT) {
        fs::rename(&path, dir.join(format!("{LOG}.1")))?;
    }
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(&path)?;
    let metadata = file.metadata()?;
    if metadata.uid() != private_file::running_user()? || metadata.mode() & 0o077 != 0 {
        return Err(PrivateFileError::Exposed.into());
    }
    let mut line = serde_json::to_vec(entry).map_err(io::Error::from)?;
    line.push(b'\n');
    file.write_all(&line)?;
    file.sync_all()?;
    Ok(())
}
