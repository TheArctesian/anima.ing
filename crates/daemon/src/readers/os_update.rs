//! Reads the status of the updater of Anima OS from the socket of the image,
//! `/run/anima-update-status.sock` (R-905, `os/modules/updates.nix`). For each connection the socket runs the fixed command
//! `anima-os-update remote-status` as root and takes no request, so the daemon needs no right
//! to update. Parsing is in [`daemon_core::os_update_status`] (MET-016).

#[cfg(test)]
mod tests;

use std::{path::Path, time::Duration};

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchOsUpdate;
use serde::Deserialize;
use tokio::{io::AsyncReadExt as _, net::UnixStream};

/// The most bytes of one status; `remote-status` holds each of its records to 64 KiB.
const MOST_BYTES: u64 = 256 * 1024;

/// How long one read may take; the status reads local files only.
const READ_TIMEOUT: Duration = Duration::from_secs(20);

/// Why the status could not be read. Each text is fixed: nothing of the device is in it (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Unreadable {
    #[error("the status socket of the updater could not be read")]
    Socket(#[source] std::io::Error),
    #[error("the status of the updater took more than 20 seconds")]
    Timeout,
    #[error("the status of the updater is larger than 256 KiB")]
    TooLarge,
    #[error("the updater gave no status")]
    NoStatus,
}

/// The output of a command of `anima-os-update`.
#[derive(Deserialize)]
struct Output {
    ok: bool,
    #[serde(default)]
    value: serde_json::Value,
}

/// The report of the status at `socket`, read at `now`. `Ok(None)` when there is no socket (an
/// image older than R-905, or not Anima OS) or when the status gives no report.
///
/// # Errors
/// The socket refused the connection or broke, the status took too long or was too large, or the
/// updater gave no status.
pub async fn read(socket: &Path, now: DateTime<Utc>) -> Result<Option<BatchOsUpdate>, Unreadable> {
    let stream = match UnixStream::connect(socket).await {
        Ok(stream) => stream,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(Unreadable::Socket(error)),
    };
    let mut bytes = Vec::new();
    tokio::time::timeout(
        READ_TIMEOUT,
        stream.take(MOST_BYTES + 1).read_to_end(&mut bytes),
    )
    .await
    .map_err(|_| Unreadable::Timeout)?
    .map_err(Unreadable::Socket)?;
    if u64::try_from(bytes.len()).map_or(true, |read| read > MOST_BYTES) {
        return Err(Unreadable::TooLarge);
    }
    let output: Output = serde_json::from_slice(&bytes).map_err(|_| Unreadable::NoStatus)?;
    if !output.ok {
        return Err(Unreadable::NoStatus);
    }
    Ok(daemon_core::os_update_status::report(&output.value, now))
}
