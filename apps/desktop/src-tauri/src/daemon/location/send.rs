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
    Background(bool),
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
    let folder = std::fs::symlink_metadata(&home).map_err(|_| DaemonError::Unavailable)?;
    #[cfg(windows)]
    if !folder.is_dir() || !anima_windows::files::secure(&home, true).unwrap_or(false) {
        return Err(DaemonError::Unavailable);
    }
    #[cfg(unix)]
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
    let consent = home.join("map-consent");
    if let Some(Update::Background(allowed)) = update {
        if allowed {
            write_private(&consent, device.as_bytes()).map_err(|_| DaemonError::Unavailable)?;
        } else if let Err(e) = std::fs::remove_file(&consent)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(DaemonError::Unavailable);
        }
    }
    if let Some(Update::Report(report)) = update {
        send(&home, device, report)?;
    }
    Ok(std::fs::read(consent).is_ok_and(|bytes| bytes == device.as_bytes()))
}

fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let temporary = path.with_extension(Uuid::now_v7().to_string());
    #[cfg(unix)]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt as _;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?
    };
    #[cfg(windows)]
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
