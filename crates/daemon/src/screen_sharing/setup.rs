//! One setup of krfb (LVS-002 to LVS-004): find it, write the new password, run it, and check
//! that it listens. krfb writes its passwords back into `krfbrc` when it stops, so it is stopped
//! before the file changes.

use std::time::Duration;

use daemon_core::wire::VncPassword;

use super::krfb::{CommandError, Host};
use super::krfbrc;
use super::record::{Record, RecordError};
use crate::config::private_file::PrivateFileError;

/// How long krfb may take to listen after its start.
const LISTEN_WAIT: Duration = Duration::from_secs(15);

/// The end of a setup that did not set the password. No variant holds the password (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("this computer has no krfb")]
    NoServer,
    #[error("no random password could be made")]
    Password,
    #[error("krfbrc could not be read: {0}")]
    Read(std::io::ErrorKind),
    #[error("krfbrc could not be written: {0}")]
    Write(#[from] PrivateFileError),
    #[error("{0}")]
    Record(#[from] RecordError),
    #[error("the user unit of krfb could not be written: {0}")]
    Unit(std::io::ErrorKind),
    #[error("krfb has no user unit and is not on PATH")]
    NoBinary,
    #[error(transparent)]
    Command(#[from] CommandError),
    #[error("krfb did not listen on its port within 15 seconds")]
    NotListening,
}

/// Sets krfb up with `password` and gives the password back when krfb listens with it.
///
/// # Errors
/// [`SetupError`] for each step that fails; [`SetupError::NoServer`] when krfb is absent.
pub async fn set_up(
    host: &Host,
    record: &Record,
    password: VncPassword,
) -> Result<VncPassword, SetupError> {
    let found = host.find().ok_or(SetupError::NoServer)?;
    if found.unit {
        host.systemctl("stop").await?;
    }
    let path = host.krfbrc();
    let text = krfbrc::read(&path).map_err(|error| SetupError::Read(error.kind()))?;
    krfbrc::replace(&path, &krfbrc::with_password(&text, password.expose()))?;
    record.keep(password.expose())?;
    if !found.unit {
        let binary = found.binary.ok_or(SetupError::NoBinary)?;
        install_unit(host, &binary).await?;
    }
    host.systemctl("restart").await?;
    if host.listens_within(LISTEN_WAIT).await {
        Ok(password)
    } else {
        Err(SetupError::NotListening)
    }
}

/// Writes krfb's user unit, with the patched plugin for a krfb older than 24.02 (LVS-D1), and
/// enables it.
async fn install_unit(host: &Host, binary: &std::path::Path) -> Result<(), SetupError> {
    let plugins = if host.needs_restore_plugin().await == Some(true) {
        let plugins = host.patched_plugin();
        if plugins.is_none() {
            report::no_patched_plugin();
        }
        plugins
    } else {
        None
    };
    let file = host.unit_file();
    let write = |file: &std::path::Path| -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, super::krfb::unit_text(binary, plugins))
    };
    write(&file).map_err(|error| SetupError::Unit(error.kind()))?;
    host.systemctl("daemon-reload").await?;
    host.systemctl("enable").await?;
    Ok(())
}

mod report {
    pub fn no_patched_plugin() {
        tracing::warn!(
            "krfb is older than 24.02 and the patched plugin is not installed; the portal asks for permission at each start of krfb (LVS-D1)"
        );
    }
}
