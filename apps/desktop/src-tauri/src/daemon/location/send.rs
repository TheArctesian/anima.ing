//! Hand the system observation only to this user's daemon for this hub and device.
use super::{DaemonError, from_main, hub_origin};
use daemon_core::wire::LocationReport;
#[cfg(unix)]
use std::os::unix::{fs::MetadataExt, net::UnixDatagram};
use tauri::{Runtime, Webview};
use uuid::Uuid;

#[derive(serde::Deserialize)]
struct Enrollment {
    device: Uuid,
    hub: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Update {
    Report(LocationReport),
}

#[tauri::command]
pub async fn daemon_location<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    device: Uuid,
    update: Option<Update>,
) -> Result<bool, DaemonError> {
    from_main(webview.label())?;
    let home = crate::link::daemon_home().ok_or(DaemonError::NoHome)?;
    if enrolled_device(&home, &origin)? != device {
        return Err(DaemonError::Origin);
    }
    if let Some(Update::Report(report)) = update {
        send(&home, device, report)?;
    }
    Ok(true)
}

/// Only the daemon of this OS user and the selected hub can identify the computer.
pub(crate) fn enrolled_device(home: &std::path::Path, origin: &str) -> Result<Uuid, DaemonError> {
    let folder = std::fs::symlink_metadata(home).map_err(|_| DaemonError::Unavailable)?;
    #[cfg(windows)]
    if !folder.is_dir() || !anima_windows::files::secure(home, true).unwrap_or(false) {
        return Err(DaemonError::Unavailable);
    }
    #[cfg(unix)]
    if !folder.is_dir()
        || folder.uid() != nix::unistd::getuid().as_raw()
        || folder.mode() & 0o077 != 0
    {
        return Err(DaemonError::Unavailable);
    }
    let expected = hub_origin(origin).ok_or(DaemonError::Origin)?;
    let path = home.join("daemon.json");
    let file = std::fs::symlink_metadata(&path).map_err(|_| DaemonError::Unavailable)?;
    if !file.is_file() || file.len() > 65536 {
        return Err(DaemonError::Unavailable);
    }
    #[cfg(unix)]
    if file.uid() != folder.uid() || file.mode() & 0o022 != 0 {
        return Err(DaemonError::Unavailable);
    }
    let config = std::fs::read(path).map_err(|_| DaemonError::Unavailable)?;
    let enrolled: Enrollment =
        serde_json::from_slice(&config).map_err(|_| DaemonError::Unavailable)?;
    if enrolled.hub != expected.as_str() {
        return Err(DaemonError::Origin);
    }
    Ok(enrolled.device)
}

#[cfg(windows)]
fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let temporary = path.with_extension(Uuid::now_v7().to_string());
    let mut file = anima_windows::files::create_new(&temporary)?;
    let written = file.write_all(bytes);
    drop(file);
    let result = written.and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

fn send(home: &std::path::Path, device: Uuid, report: LocationReport) -> Result<(), DaemonError> {
    let bytes = serde_json::to_vec(&(device, report)).map_err(|_| DaemonError::Unavailable)?;
    #[cfg(windows)]
    write_private(&home.join("map-fix"), &bytes).map_err(|_| DaemonError::Unavailable)?;
    #[cfg(unix)]
    {
        let socket = UnixDatagram::unbound().map_err(|_| DaemonError::Unavailable)?;
        socket
            .set_nonblocking(true)
            .map_err(|_| DaemonError::Unavailable)?;
        socket
            .send_to(&bytes, home.join("map.sock"))
            .map_err(|_| DaemonError::Unavailable)?;
    }
    Ok(())
}
