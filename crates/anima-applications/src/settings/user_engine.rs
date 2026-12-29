//! The first settings file for an engine of a user (contract K10 Sections 6.4.1 and 6.4.2; R-246):
//! the administrator writes it once, in a folder of root, and the applications program that runs
//! as that user only reads it. It starts no program of Docker and opens no socket of an engine.
use std::{
    fs::File,
    io::{self, Write as _},
    os::unix::fs::MetadataExt as _,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use rustix::fs::{Mode, OFlags};

use super::{EngineKind, Managed, SettingsFault, read};

/// What the administrator records for an engine of a user.
pub struct UserEngine<'a> {
    /// The Unix socket of the engine, which the user owns.
    pub socket: &'a str,
    pub docker: &'a str,
    pub compose: &'a str,
    /// The user who owns the engine: the applications program runs as this user and accepts only
    /// the daemon of this user.
    pub user: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum UserSetupError {
    #[error("run Hosting setup as root")]
    Root,
    #[error("the owner of the engine could not be resolved, or it is root")]
    User,
    #[error("the folder of the settings file is not a folder of root that only root can write")]
    Folder,
    #[error("Hosting settings already exist. Set Manage applications off first.")]
    Existing,
    #[error("the system clock is earlier than the Unix epoch")]
    Clock,
    #[error(transparent)]
    Invalid(#[from] SettingsFault),
    #[error("the settings file could not be written ({0})")]
    Io(io::ErrorKind),
}

impl From<io::Error> for UserSetupError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl From<rustix::io::Errno> for UserSetupError {
    fn from(error: rustix::io::Errno) -> Self {
        if error == rustix::io::Errno::EXIST {
            Self::Existing
        } else {
            io::Error::from(error).into()
        }
    }
}

/// Writes the settings `file` for `engine`, with each other setting as after the install. The
/// file must not exist; its folder must be of root and not writable by a group or others.
///
/// # Errors
/// The caller is not root, the user is root or unknown, the folder is not of root, the file
/// exists, or it cannot be written.
pub fn install_user_engine(file: &Path, engine: &UserEngine<'_>) -> Result<(), UserSetupError> {
    if !rustix::process::geteuid().is_root() {
        return Err(UserSetupError::Root);
    }
    let known = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(engine.user))
        .ok()
        .flatten()
        .is_some_and(|user| !user.uid.is_root());
    if !known {
        return Err(UserSetupError::User);
    }
    let set_on_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| UserSetupError::Clock)?
        .as_secs();
    let text = Managed {
        engine: EngineKind::User,
        socket: engine.socket.to_owned(),
        docker: engine.docker.to_owned(),
        compose: engine.compose.to_owned(),
        accepted_user: engine.user,
        set_on_at,
    }
    .settings_text(false);
    read(&text)?;
    let folder = file.parent().ok_or(UserSetupError::Folder)?;
    let metadata = folder.symlink_metadata()?;
    if !metadata.is_dir() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
        return Err(UserSetupError::Folder);
    }
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let readable = Mode::RUSR | Mode::WUSR | Mode::RGRP | Mode::ROTH;
    let created = rustix::fs::open(file, flags, readable)?;
    rustix::fs::fchmod(&created, readable)?;
    let mut written = File::from(created);
    written.write_all(text.as_bytes())?;
    written.sync_all()?;
    Ok(())
}
