//! The user-editable settings document. No caller supplies a filesystem path.

mod document;
#[cfg(test)]
mod tests;

use anima_cli::{environment::process_config_dir, private_file};
use serde::Serialize;
use serde_json::Value;
use std::{fs::File, io::Read as _, path::Path, sync::Mutex};

const NAME: &str = "settings.json";
static WRITING: Mutex<()> = Mutex::new(());

#[derive(Debug, thiserror::Error, Serialize)]
pub enum SettingsError {
    #[error("The settings folder is unavailable.")]
    Folder,
    #[error("The settings file could not be read.")]
    Read,
    #[error("The settings file is invalid. Correct it before saving settings.")]
    Invalid,
    #[error("The settings file changed. Reload it before saving again.")]
    Changed,
    #[error("The settings file could not be saved.")]
    Write,
    #[error("The settings file could not be opened.")]
    Open,
}

#[derive(Serialize)]
pub struct Shown {
    path: String,
    text: Option<String>,
}

fn read(folder: &Path) -> Result<Shown, SettingsError> {
    let path = folder.join(NAME);
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Shown {
                path: path.to_string_lossy().into_owned(),
                text: None,
            });
        }
        Err(_) => return Err(SettingsError::Read),
    };
    let mut text = String::new();
    file.take(private_file::LIMIT as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|_| SettingsError::Read)?;
    if text.len() > private_file::LIMIT {
        return Err(SettingsError::Invalid);
    }
    document::parse(&text)?;
    Ok(Shown {
        path: path.to_string_lossy().into_owned(),
        text: Some(text),
    })
}

fn write(folder: &Path, expected: Option<&str>, value: &Value) -> Result<Shown, SettingsError> {
    let _guard = WRITING.lock().map_err(|_| SettingsError::Write)?;
    let current = read(folder)?;
    if current.text.as_deref() != expected {
        return Err(SettingsError::Changed);
    }
    let text = serde_json::to_string_pretty(value).map_err(|_| SettingsError::Invalid)? + "\n";
    if text.len() > private_file::LIMIT {
        return Err(SettingsError::Invalid);
    }
    document::parse(&text)?;
    private_file::write(folder, NAME, text.as_bytes()).map_err(|_| SettingsError::Write)?;
    Ok(Shown {
        path: current.path,
        text: Some(text),
    })
}

async fn run<T: Send + 'static>(
    job: impl FnOnce(&Path) -> Result<T, SettingsError> + Send + 'static,
) -> Result<T, SettingsError> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = process_config_dir().ok_or(SettingsError::Folder)?;
        job(&folder)
    })
    .await
    .map_err(|_| SettingsError::Read)?
}

#[tauri::command]
pub async fn settings_file_read() -> Result<Shown, SettingsError> {
    run(read).await
}

#[tauri::command]
pub async fn settings_file_write(
    expected: Option<String>,
    document: Value,
) -> Result<Shown, SettingsError> {
    run(move |folder| write(folder, expected.as_deref(), &document)).await
}

#[tauri::command]
pub async fn settings_file_open() -> Result<(), SettingsError> {
    run(|folder| {
        // An invalid document must remain openable for correction.
        let path = folder.join(NAME);
        #[cfg(target_os = "macos")]
        let opener = "/usr/bin/open";
        #[cfg(target_os = "linux")]
        let opener = "xdg-open";
        #[cfg(windows)]
        let opener = "explorer.exe";
        crate::os_program::open_within(opener, path.as_os_str(), crate::os_program::OPENER_PATIENCE)
            .map_err(|_| SettingsError::Open)
    })
    .await
}
