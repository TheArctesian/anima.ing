//! The home folder of a run on the hub: the runner writes the copied sign-in of the program there
//! (THR-264). The folder is the hub user's alone (mode 0700) and the login file is 0600. The
//! file is written again before each run, so the copy of the hub stays the one source; the
//! program can refresh its own tokens in it during the run, and the rotation of the copy of the
//! hub is a point of the security read TH198.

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
    write_private(&home.join(login_file(program)), opened.expose())
        .map_err(|error| Error::RunnerFiles(error.kind()))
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
