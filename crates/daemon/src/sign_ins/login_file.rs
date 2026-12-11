//! The read of the login file of a program (K8 Section 14.4, steps 3 to 6). The path is fixed
//! for each program, below the home folder that the user database names (not `HOME`,
//! `CLAUDE_CONFIG_DIR` or `CODEX_HOME`). Each folder and the file are opened without following a
//! link, relative to the folder above, and each check runs on the open descriptor, never on the
//! path, so a link or a swap between the check and the read gives nothing. The bytes go into one
//! buffer that never moves and is wiped when it is dropped. No error names the path.

use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};

use daemon_core::wire::{MAX_SIGN_IN_BYTES, SignInBytes, SignInCopyState, is_one_object};
use rustix::fs::{FileType, Mode, OFlags, fstat, open, openat};
use rustix::io::Errno;

use super::Program;
use crate::config::private_file::read_limited;

/// The folders below the home folder and the name of the login file of `program`.
const fn place_of(program: Program) -> (&'static str, &'static str) {
    match program {
        Program::ClaudeCode => (".claude", ".credentials.json"),
        Program::Codex => (".codex", "auth.json"),
    }
}

/// What `fstat` says of an open descriptor, as the checks need it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    pub file_type: FileType,
    pub owner: u32,
    /// The permission bits, `0o7777` at most.
    pub mode: u32,
    pub links: u64,
    pub size: u64,
}

/// A folder of the path: a folder of `user` that the group and others cannot write.
///
/// # Errors
/// `refused` for each other folder.
pub fn judged_folder(facts: &Facts, user: u32) -> Result<(), SignInCopyState> {
    let fits =
        facts.file_type == FileType::Directory && facts.owner == user && facts.mode & 0o022 == 0;
    if fits {
        Ok(())
    } else {
        Err(SignInCopyState::Refused)
    }
}

/// The file: a regular file of `user` with no access for the group or others, one link, and 1 to
/// 65 536 bytes (K8 Section 14.4, step 5).
///
/// # Errors
/// `refused` for the type, the owner, the mode or the links; `too_large` past 65 536 bytes;
/// `unreadable` for an empty file.
#[expect(
    clippy::verbose_bit_mask,
    reason = "the mask names the group and other bits as `chmod` does"
)]
pub fn judged_file(facts: &Facts, user: u32) -> Result<(), SignInCopyState> {
    let private = facts.file_type == FileType::RegularFile
        && facts.owner == user
        && facts.mode & 0o077 == 0
        && facts.links == 1;
    match facts.size {
        _ if !private => Err(SignInCopyState::Refused),
        0 => Err(SignInCopyState::Unreadable),
        size if size > MAX_SIGN_IN_BYTES as u64 => Err(SignInCopyState::TooLarge),
        _ => Ok(()),
    }
}

/// The state of a failed open: no file is `missing`; a link (`ELOOP`), a file where a folder
/// should be and each other failure is `refused`.
const fn opened(error: Errno) -> SignInCopyState {
    if matches!(error, Errno::NOENT) {
        SignInCopyState::Missing
    } else {
        SignInCopyState::Refused
    }
}

#[cfg_attr(
    not(target_os = "macos"),
    expect(
        clippy::useless_conversion,
        reason = "`st_mode` and `st_nlink` are wider on Linux than on macOS"
    )
)]
fn facts_of(fd: impl AsFd) -> Result<Facts, SignInCopyState> {
    let stat = fstat(fd).map_err(|_| SignInCopyState::Unreadable)?;
    Ok(Facts {
        file_type: FileType::from_raw_mode(stat.st_mode),
        owner: stat.st_uid,
        mode: u32::from(stat.st_mode) & 0o7777,
        links: u64::from(stat.st_nlink),
        size: u64::try_from(stat.st_size).unwrap_or(0),
    })
}

/// The home folder of `user` in the user database.
#[must_use]
pub fn home_of(user: u32) -> Option<PathBuf> {
    let found = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(user)).ok()??;
    found.dir.is_absolute().then_some(found.dir)
}

/// The login file of `program` below `home`, read for `user` by the steps of K8 Section 14.4.
///
/// # Errors
/// The state that the copy sends instead: `missing`, `refused`, `too_large` or `unreadable`.
pub fn read(home: &Path, program: Program, user: u32) -> Result<SignInBytes, SignInCopyState> {
    let (folder, name) = place_of(program);
    let folders = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let top: OwnedFd = open(home, folders, Mode::empty()).map_err(opened)?;
    let below = openat(&top, folder, folders | OFlags::NOFOLLOW, Mode::empty()).map_err(opened)?;
    judged_folder(&facts_of(&below)?, user)?;
    let file_flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = openat(&below, name, file_flags, Mode::empty()).map_err(opened)?;
    judged_file(&facts_of(&file)?, user)?;
    let bytes = read_limited(std::fs::File::from(file), MAX_SIGN_IN_BYTES).map_err(|error| {
        if error.kind() == std::io::ErrorKind::FileTooLarge {
            SignInCopyState::TooLarge
        } else {
            SignInCopyState::Unreadable
        }
    })?;
    if !is_one_object(&bytes) {
        return Err(SignInCopyState::Unreadable);
    }
    SignInBytes::new(bytes).ok_or(SignInCopyState::Unreadable)
}
