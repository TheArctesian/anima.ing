//! Explicit global consent and the separate, enrollment-bound workspace scope.
use super::{Home, SETTINGS, UsageSettings, Uuid, authorized, private_file};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    share_transcripts: bool,
    #[serde(default, deserialize_with = "scope")]
    workspace: Option<Workspace>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workspace {
    path: std::path::PathBuf,
    hub: String,
    device: Uuid,
}

// An absent scope is the original global choice. Explicit null is invalid.
fn scope<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<Workspace>, D::Error> {
    Workspace::deserialize(input).map(Some)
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

#[derive(PartialEq, Eq)]
pub(crate) struct Consent {
    dir: std::path::PathBuf,
    pub(crate) path: std::path::PathBuf,
    since: chrono::DateTime<chrono::Utc>,
}

impl Consent {
    pub(crate) fn includes(
        &self,
        folder: &std::path::Path,
        started: chrono::DateTime<chrono::Utc>,
    ) -> bool {
        (self.path == folder
            || crate::remote_code::policy::projects::registered(&self.dir, &self.path, folder))
            && started > self.since
    }
}

pub(crate) fn workspace(home: &Home) -> Option<Consent> {
    use crate::remote_code::policy;
    let modified = |name: &str| {
        home.dir()
            .join(name)
            .symlink_metadata()
            .ok()?
            .modified()
            .ok()
    };
    let since = modified(SETTINGS)?.max(modified(policy::SETTINGS)?).into();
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
        && agent_threads::project::phone::workspace_name(path.file_name()?.to_str()?)
        && path.canonicalize().ok()? == path
        && private_file::folder_private(&path).ok()?)
    .then_some(Consent {
        dir: home.dir().to_owned(),
        path,
        since,
    })
}

pub(super) fn permitted_now(home: &Home, policy: &UsageSettings, folder: Option<&Consent>) -> bool {
    match folder {
        None => authorized(home, policy),
        Some(path) => {
            workspace(home).as_ref() == Some(path)
                && UsageSettings::read(home).ok().as_ref() == Some(policy)
        }
    }
}
