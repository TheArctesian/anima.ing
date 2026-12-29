//! Reads the status of the updater of Anima OS from the socket of the image,
//! `/run/anima-update-status.sock` (R-905, `os/modules/updates.nix`). For each connection the socket runs the fixed command
//! `anima-os-update remote-status` as root and takes no request, so the daemon needs no right
//! to update. Parsing is in [`daemon_core::os_update_status`] (MET-016).

#[cfg(test)]
pub(super) mod tests;

use std::{path::Path, time::Duration};

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchOsUpdate;
use serde::Deserialize;

use super::os_socket::{self, Unreadable};

/// How long one read may take; the status reads local files only.
const READ_TIMEOUT: Duration = Duration::from_secs(20);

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
    let Some(bytes) = os_socket::read(socket, READ_TIMEOUT).await? else {
        return Ok(None);
    };
    let output: Output = serde_json::from_slice(&bytes).map_err(|_| Unreadable::NoReport)?;
    if !output.ok {
        return Err(Unreadable::NoReport);
    }
    Ok(daemon_core::os_update_status::report(&output.value, now))
}
