//! Hand the system observation only to this user's daemon for this hub and device.
use super::{DaemonError, from_main, hub_origin};
use daemon_core::wire::LocationReport;
use std::os::unix::{fs::MetadataExt, net::UnixDatagram};
use tauri::{Runtime, Webview};
use uuid::Uuid;

#[derive(serde::Deserialize)]
struct Enrollment {
    device: Uuid,
    hub: String,
}

#[tauri::command]
pub async fn daemon_location<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    device: Uuid,
    report: LocationReport,
) -> Result<(), DaemonError> {
    from_main(webview.label())?;
    let home = crate::link::daemon_home().ok_or(DaemonError::NoHome)?;
    let folder = std::fs::symlink_metadata(&home).map_err(|_| DaemonError::Unavailable)?;
    if !folder.is_dir()
        || folder.uid() != nix::unistd::getuid().as_raw()
        || folder.mode() & 0o077 != 0
    {
        return Err(DaemonError::Unavailable);
    }
    let expected = hub_origin(&origin).ok_or(DaemonError::Origin)?;
    let config = std::fs::read(home.join("daemon.json")).map_err(|_| DaemonError::Unavailable)?;
    let enrolled: Enrollment =
        serde_json::from_slice(&config).map_err(|_| DaemonError::Unavailable)?;
    if enrolled.device != device || enrolled.hub != expected.as_str() {
        return Err(DaemonError::Origin);
    }
    let bytes = serde_json::to_vec(&(device, report)).map_err(|_| DaemonError::Unavailable)?;
    let socket = UnixDatagram::unbound().map_err(|_| DaemonError::Unavailable)?;
    socket
        .set_nonblocking(true)
        .map_err(|_| DaemonError::Unavailable)?;
    socket
        .send_to(&bytes, home.join("map.sock"))
        .map_err(|_| DaemonError::Unavailable)?;
    Ok(())
}
