//! Initialize only a fresh personal enrollment. Never adopt an existing checkout.
use super::{Home, SettingsError, StartHereError, policy, private_file};
use agent_threads::drive::{Mode, Program};
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;
use uuid::Uuid;

/// Create the private phone workspace without enabling global transcript sharing.
///
/// # Errors
/// Returns an error if the dedicated directory or either private setting cannot be written.
pub fn first_workspace(home: &Home, user: &Path) -> Result<bool, StartHereError> {
    let dir = home.dir();
    let sync = "thread-sync.json";
    if !user.is_absolute()
        || [sync, policy::SETTINGS]
            .iter()
            .any(|name| dir.join(name).symlink_metadata().is_ok())
    {
        return Ok(false);
    }
    let Some(config) = home.read_config()? else {
        return Ok(false);
    };
    let Some(user) = policy::real(user) else {
        return Ok(false);
    };
    let Some(folder) = create_root(&user)? else {
        return Ok(false);
    };
    let project = Uuid::now_v7();
    let settings = policy::Settings {
        threads: true,
        ceiling: Mode::Ask,
        allowed_folders: vec![folder.clone()],
        targets: [Program::ClaudeCode, Program::Codex]
            .map(|program| policy::Target {
                project,
                folder: folder.clone(),
                program,
            })
            .to_vec(),
    };
    let scoped = serde_json::json!({"shareTranscripts":true, "workspace":{"path":folder, "device":config.device, "hub":config.hub.as_text()}});
    for (name, bytes) in [
        (sync, serde_json::to_vec(&scoped)),
        (policy::SETTINGS, serde_json::to_vec(&settings)),
    ] {
        let bytes = bytes.map_err(|_| SettingsError::Unreadable)?;
        let mut file =
            tempfile::NamedTempFile::new_in(dir).map_err(private_file::PrivateFileError::Io)?;
        std::io::Write::write_all(&mut file, &bytes).map_err(private_file::PrivateFileError::Io)?;
        file.persist_noclobber(dir.join(name))
            .map_err(|e| private_file::PrivateFileError::Io(e.error))?;
    }
    Ok(true)
}

fn create_root(user: &Path) -> Result<Option<std::path::PathBuf>, StartHereError> {
    let preferred = user.join("Anima-Workspaces");
    // Never adopt the contents of an existing path, even an empty private
    // directory. The same exclusive mkdir protects the fallback from races.
    #[cfg(unix)]
    let folder = if preferred.symlink_metadata().is_ok() {
        user.join(format!(
            "Anima-Workspaces-{}",
            rustix::process::getuid().as_raw()
        ))
    } else {
        preferred
    };
    #[cfg(windows)]
    let folder = preferred;
    #[cfg(unix)]
    let made = std::fs::DirBuilder::new().mode(0o700).create(&folder);
    #[cfg(windows)]
    let made = std::fs::create_dir(&folder).and_then(|()| anima_windows::files::protect(&folder));
    if let Err(error) = made {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            return Ok(None);
        }
        return Err(StartHereError::Folder(folder.display().to_string()));
    }
    if !private_file::folder_private(&folder).unwrap_or(false) || folder.to_str().is_none() {
        return Ok(None);
    }
    Ok(Some(folder))
}
