//! Explicit global consent and the separate, enrollment-bound workspace scope.
use super::{Home, SETTINGS, UsageSettings, Uuid, authorized, private_file};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    share_transcripts: bool,
    workspace: Option<Workspace>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workspace {
    path: std::path::PathBuf,
    hub: String,
    device: Uuid,
}

fn settings(home: &Home) -> Option<Settings> {
    private_file::read(&home.dir().join(SETTINGS))
        .ok()
        .flatten()
        .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
}

pub(crate) fn enabled(home: &Home) -> bool {
    settings(home).is_some_and(|s| s.share_transcripts && s.workspace.is_none())
}

pub(crate) fn workspace(home: &Home) -> Option<std::path::PathBuf> {
    let scope = settings(home).filter(|s| s.share_transcripts)?.workspace?;
    let config = home.read_config().ok()??;
    if scope.device != config.device
        || scope.hub != config.hub.as_text()
        || !crate::remote_code::policy::read_file(home.dir())
            .ok()?
            .threads
    {
        return None;
    }
    let path = scope.path;
    (path.is_absolute()
        && path.ends_with("Anima-Workspaces")
        && path.canonicalize().ok()? == path
        && private_file::folder_private(&path).ok()?)
    .then_some(path)
}

pub(super) fn permitted_now(
    home: &Home,
    policy: &UsageSettings,
    folder: Option<&std::path::Path>,
) -> bool {
    match folder {
        None => authorized(home, policy),
        Some(path) => {
            workspace(home).as_deref() == Some(path)
                && UsageSettings::read(home).ok().as_ref() == Some(policy)
        }
    }
}
