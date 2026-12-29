//! The files that the user makes, with no root: the private folders of the applications program and
//! the login item of a Docker that Anima installed.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

use super::offer::Error;
use super::{Folders, docker};

/// The folders of the user, private, and an empty client configuration; the old record of the
/// pair of a hub goes (Section 6.4.2). Root writes nothing below the home folder.
pub fn prepare(folders: &Folders, uid: u32) -> Result<(), Error> {
    for folder in [
        &folders.base,
        &folders.root,
        &folders.client,
        &folders.socket,
    ] {
        private_folder(folder, uid).map_err(Error::Folder)?;
    }
    if let Some(logs) = folders.log.parent() {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(logs)
            .map_err(Error::Folder)?;
    }
    let client = folders.client.join("config.json");
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(&client)
    {
        Ok(mut file) => file.write_all(b"{}\n").map_err(Error::Folder)?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(Error::Folder(error)),
    }
    remove_pair(folders)
}

/// The record of the pair of a hub goes, so that a new "on" pairs again.
pub fn remove_pair(folders: &Folders) -> Result<(), Error> {
    match fs::remove_file(folders.pair()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Error::Folder(error)),
    }
}

/// A folder of `uid` that only `uid` can use; never a link.
fn private_folder(folder: &Path, uid: u32) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(folder) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let found = fs::symlink_metadata(folder)?;
    if !found.is_dir() || found.uid() != uid {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    fs::set_permissions(folder, std::os::unix::fs::PermissionsExt::from_mode(0o700))
}

/// The Docker that Anima installed opens at each login of the user, so that the applications come
/// back after a restart. A Docker that the person installed keeps their choice.
pub fn open_at_login(home: &Path) -> io::Result<()> {
    let file = docker::login_file(home);
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, docker::LOGIN_TEXT)
}
