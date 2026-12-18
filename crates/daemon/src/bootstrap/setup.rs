//! The files of the layout of the second unit, and the checks of the daemon's own folder before
//! they are written. The folder is only read here: its owner, its modes and its files stay
//! (ROL-018), and no file in it is opened, so the token never passes through this program.

use std::fs::File;
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use super::files;
use super::journal::KeptUnit;
use super::layout::{DAEMON_UNIT, Paths, UPDATE_PATH_FILE, UPDATE_UNIT_FILE};

/// The second unit and its path unit of task U6-daemon, as the U3 system-unit record measured them.
pub const UPDATE_UNIT_TEXT: &str = include_str!("../../units/anima-daemon-update.system.unit");
pub const UPDATE_PATH_TEXT: &str = include_str!("../../units/anima-daemon-update.system.path");

/// A unit file is public text: systemd and the operator read it.
const UNIT_MODE: u32 = 0o644;
/// The files that a daemon with a token has in its folder (MET-013, MET-019).
const ENROLLED: [&str; 2] = ["token", "daemon.json"];

/// Why the daemon's own folder is not as an enrolled system unit leaves it.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HomeError {
    #[error("there is no account {}", super::layout::ACCOUNT)]
    NoAccount,
    #[error("{} is not a real folder of the account {}, closed to others", .0.display(), super::layout::ACCOUNT)]
    Folder(PathBuf),
    #[error("{} is not a plain file of the account {}, closed to others: is the daemon enrolled?", .0.display(), super::layout::ACCOUNT)]
    File(PathBuf),
}

/// The user and group numbers of the account `name` in the text of `/etc/passwd`.
#[must_use]
pub fn account_ids(passwd: &str, name: &str) -> Option<(u32, u32)> {
    passwd.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        match fields.as_slice() {
            [found, _, uid, gid, ..] if *found == name => {
                Some((uid.parse().ok()?, gid.parse().ok()?))
            }
            _ => None,
        }
    })
}

/// Whether the facts of one entry of the folder are those of a private entry of `uid`.
#[must_use]
#[expect(
    clippy::verbose_bit_mask,
    reason = "a mask of the permission bits reads as the mode"
)]
pub const fn private_of(mode: u32, owner: u32, uid: u32) -> bool {
    owner == uid && mode & 0o077 == 0
}

/// The daemon's folder belongs to its account and holds an enrolment.
///
/// # Errors
/// [`HomeError`] for the first entry that is not so; a link is never followed.
pub fn home_ready(paths: &Paths, uid: u32) -> Result<(), HomeError> {
    let folder = std::fs::symlink_metadata(&paths.home)
        .ok()
        .filter(|found| found.is_dir() && private_of(found.mode(), found.uid(), uid));
    if folder.is_none() {
        return Err(HomeError::Folder(paths.home.clone()));
    }
    for name in ENROLLED {
        let path = paths.home.join(name);
        let plain = std::fs::symlink_metadata(&path)
            .is_ok_and(|found| found.is_file() && private_of(found.mode(), found.uid(), uid));
        if !plain {
            return Err(HomeError::File(path));
        }
    }
    Ok(())
}

/// The text of the daemon unit that starts the program of the second unit.
///
/// # Errors
/// The error of the template.
pub fn daemon_unit(paths: &Paths) -> Result<String, crate::units::render::RenderError> {
    let text = crate::units::render::system_unit(&paths.current())?;
    Ok(text.replace(
        HOME_LINE,
        &format!("Environment=ANIMA_DAEMON_HOME={}\n", paths.home.display()),
    ))
}

/// The line of the template that names the daemon's folder, which is the folder of `paths`.
pub const HOME_LINE: &str = "Environment=ANIMA_DAEMON_HOME=/var/lib/anima-daemon\n";

/// The largest unit file that is read.
pub const MAX_UNIT_BYTES: u64 = 64 * 1024;

/// Keeps the legacy daemon unit in the bootstrap's own folder, for a rollback, and gives its text
/// and what the journal keeps of it. The facts are those of the one file that is read.
///
/// # Errors
/// The I/O error of the read or of the write.
pub fn keep_legacy_unit(paths: &Paths, enabled: bool) -> io::Result<(String, KeptUnit)> {
    let mut file = files::open_plain(&paths.unit(DAEMON_UNIT), MAX_UNIT_BYTES)?;
    let found = file.metadata()?;
    let mut bytes = Vec::new();
    (&mut file)
        .take(MAX_UNIT_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_UNIT_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    files::durable(&paths.legacy_unit(), &bytes, 0o600)?;
    let kept = KeptUnit {
        sha256: sha256_of(&bytes),
        mode: found.mode() & 0o777,
        uid: found.uid(),
        gid: found.gid(),
        enabled,
    };
    let text = String::from_utf8(bytes).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    Ok((text, kept))
}

/// The SHA-256 of `bytes`, in lower-case hex.
#[must_use]
pub fn sha256_of(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    sha2::Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Puts the checked copy at the name of the program and gives it the name of the updater.
///
/// # Errors
/// The I/O error of the rename or of the link.
pub fn put_programs(paths: &Paths, (copy, temporary): (File, PathBuf)) -> io::Result<()> {
    files::commit(&copy, &temporary, &paths.current())?;
    files::link_over(&paths.current(), &paths.updater())
}

/// Writes the two units of the update.
///
/// # Errors
/// The I/O error of a write.
pub fn put_update_units(paths: &Paths) -> io::Result<()> {
    files::durable(
        &paths.unit(UPDATE_UNIT_FILE),
        UPDATE_UNIT_TEXT.as_bytes(),
        UNIT_MODE,
    )?;
    files::durable(
        &paths.unit(UPDATE_PATH_FILE),
        UPDATE_PATH_TEXT.as_bytes(),
        UNIT_MODE,
    )
}

/// Writes the daemon unit `text` in place of the legacy one.
///
/// # Errors
/// The I/O error of the write.
pub fn put_daemon_unit(paths: &Paths, text: &str) -> io::Result<()> {
    files::durable(&paths.unit(DAEMON_UNIT), text.as_bytes(), UNIT_MODE)
}

/// Whether both units of the update are installed.
#[must_use]
pub fn update_units(paths: &Paths) -> bool {
    [UPDATE_UNIT_FILE, UPDATE_PATH_FILE]
        .iter()
        .all(|name| Path::new(&paths.unit(name)).exists())
}
