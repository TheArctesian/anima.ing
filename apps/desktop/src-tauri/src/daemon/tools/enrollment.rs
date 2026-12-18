//! Keep a computer's opt-out separate from the disposable webview profile.
use super::{DaemonError, from_main};
use anima_cli::{environment::process_config_dir, private_file};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::path::Path;
use tauri::{Runtime, Webview};

fn preference(dir: &Path, origin: &str, enabled: Option<bool>) -> Result<bool, DaemonError> {
    if origin.is_empty() || origin.len() > 2048 {
        return Err(DaemonError::Failed);
    }
    let name = format!(
        "enrollment-{}.off",
        URL_SAFE_NO_PAD.encode(Sha256::digest(origin.as_bytes()))
    );
    let file = dir.join(&name);
    match enabled {
        Some(false) => private_file::write(dir, &name, b"off").map_err(|_| DaemonError::Failed)?,
        Some(true) => private_file::remove(&file).map_err(|_| DaemonError::Failed)?,
        None => {}
    }
    private_file::read(&file)
        .map(|value| value.is_none())
        .map_err(|_| DaemonError::Failed)
}

#[tauri::command]
pub async fn daemon_enrollment<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    enabled: Option<bool>,
) -> Result<bool, DaemonError> {
    from_main(webview.label())?;
    tauri::async_runtime::spawn_blocking(move || {
        let dir = process_config_dir().ok_or(DaemonError::Failed)?;
        preference(&dir, &origin, enabled)
    })
    .await
    .map_err(|_| DaemonError::Failed)?
}

#[test]
fn enrollment_preference_is_per_origin_and_survives_an_empty_webview() {
    let dir = tempfile::tempdir().unwrap();
    let read = |origin, enabled| preference(dir.path(), origin, enabled).unwrap();
    assert!(read("https://a", None));
    assert!(!read("https://a", Some(false)));
    assert!(read("https://b", None));
    assert!(!read("https://a", None));
    assert!(read("https://a", Some(true)));
    assert!(read("https://a", None));
}
