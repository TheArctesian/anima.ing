//! The home folder of a run on the hub: the runner writes the copied sign-in of the program there
//! (THR-264). The folder is the hub user's alone (mode 0700) and the login file is 0600. The
//! file is written again before each run, so the copy of the hub stays the one source; the
//! program can refresh its own tokens in it during the run, and the rotation of the copy of the
//! hub is a point of the security read TH198.
//!
//! No sign-in of `anima` is in the home of a run (R-NEW-codev6i, TH198 finding 4): before each
//! run the runner deletes the folder where `anima` keeps its token in a file
//! (`.config/anima`), so an agent of a run cannot act as a person with a token that a run before
//! it left there. The start of the run (TH193) gives the program no `ANIMA_TOKEN`, no
//! `XDG_CONFIG_HOME` and no `ANIMA_` name (THR-040), so `anima` there has no token at all.

use std::{
    fs::{DirBuilder, OpenOptions},
    io::Write as _,
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _},
    path::Path,
};

use sqlx::PgPool;

use super::{login_file, sign_in};
use crate::fleet::{
    bots::{Error, model::Program, store::sign_ins as store},
    credentials::Vault,
};

/// Opens the copy of the sign-in of `program` and writes it as the login file of the program
/// below `home`. The error names no path and no byte of the sign-in (LOG-007).
///
/// # Errors
/// `NoHubSignIn` when the hub holds no copy; `Sealing` when the copy does not open (a different
/// key, a changed value, or a row moved to a different program or node); `RunnerFiles` when the
/// file cannot be written; `Database` or `Unreadable`.
pub async fn write_sign_in(
    db: &PgPool,
    vault: &Vault,
    program: Program,
    home: &Path,
) -> Result<(), Error> {
    let (device, sealed) = store::sealed(db, program)
        .await?
        .ok_or(Error::NoHubSignIn)?;
    let opened = sign_in::open(vault, &sealed, (program, device)).map_err(Error::Sealing)?;
    clear_anima_sign_in(home).map_err(|error| Error::RunnerFiles(error.kind()))?;
    write_private(&home.join(login_file(program)), opened.expose())
        .map_err(|error| Error::RunnerFiles(error.kind()))
}

/// Deletes `.config/anima` below `home`: the folder of the token file of `anima`. A symbolic link
/// that a run left as `.config` or as `.config/anima` is deleted itself and never followed, so the
/// runner deletes nothing outside the home.
pub(in crate::fleet::bots::runner) fn clear_anima_sign_in(home: &Path) -> std::io::Result<()> {
    let config = home.join(".config");
    let Some(kind) = metadata(&config)? else {
        return Ok(());
    };
    if !kind.is_dir() {
        return std::fs::remove_file(&config);
    }
    let anima = config.join("anima");
    match metadata(&anima)? {
        None => Ok(()),
        Some(kind) if kind.is_dir() => std::fs::remove_dir_all(&anima),
        Some(_) => std::fs::remove_file(&anima),
    }
}

/// The type of `path` without following a link; `None` when nothing is there.
fn metadata(path: &Path) -> std::io::Result<Option<std::fs::FileType>> {
    match std::fs::symlink_metadata(path) {
        Ok(found) => Ok(Some(found.file_type())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Writes `bytes` to `path` with mode 0600, in folders of mode 0700. A file that exists is
/// replaced and its mode set to 0600 again. The run has full access as the hub user, so it can
/// leave a symbolic link in its home: the folder of the file must be a real folder, and the file
/// is opened without following a link, so the sign-in never goes to a place that a link names.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    if !std::fs::symlink_metadata(folder)?.is_dir() {
        return Err(std::io::ErrorKind::NotADirectory.into());
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    file.write_all(bytes)?;
    file.sync_all()
}
