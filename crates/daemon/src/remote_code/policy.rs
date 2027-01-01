//! TH33 local settings and the same sharing eligibility check used by the K8 publisher.

#[cfg(unix)]
mod browse;
#[cfg(unix)]
pub(crate) mod projects;
use std::path::{Path, PathBuf};

use agent_threads::drive::{Mode, Program};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(unix)]
use super::wire::LaunchParameters;
#[cfg(windows)]
use crate::config::private_file;
#[cfg(unix)]
use crate::{
    config::{agent_usage::UsageSettings, home::Home, private_file},
    readers::agent_sessions::shared_repository,
    runtime::node_sessions::listed_folder,
};

/// The settings file of the owner in the daemon folder; [`super::start_here`] writes it.
pub(crate) const SETTINGS: &str = "remote-code-settings.json";

/// `threads` is the switch "Threads may start here" (TH33, off by default); `allowed_folders` is
/// its list of folders (THR-129).
#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) threads: bool,
    pub(super) allowed_folders: Vec<PathBuf>,
    pub(super) ceiling: Mode,
    pub(super) targets: Vec<Target>,
}

#[cfg(unix)]
impl Settings {
    pub(crate) fn offers(&self, program: Program) -> bool {
        self.targets
            .iter()
            .any(|t| t.program == program && self.allowed_folders.contains(&t.folder))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    ThreadsOff,
    ProgramNotPermitted,
    FolderNotPermitted,
    TargetUnavailable,
    /// An unattended start with the switch "takes work" off (USE-004, OD-THR150 B).
    SwitchOff,
    /// A continue of a session that the list of this computer does not hold in `folder`.
    SessionUnknown,
}

impl Refusal {
    /// The fixed word of the refusal for the logs (THR-044, LOG-007): never a folder or a prompt.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ThreadsOff => "hub start refused: threads may not start here",
            Self::ProgramNotPermitted => "hub start refused: program not permitted",
            Self::FolderNotPermitted => "hub start refused: folder not permitted",
            Self::TargetUnavailable => "hub start refused: target unavailable",
            Self::SwitchOff => "hub start refused: this machine takes no work",
            Self::SessionUnknown => "hub start refused: session unknown here",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Target {
    pub project: Uuid,
    pub folder: PathBuf,
    pub program: Program,
}

/// Current owner configuration. Open a fresh snapshot at each authorization boundary.
#[cfg(unix)]
pub struct Policy {
    settings: Settings,
    sharing: Option<UsageSettings>,
    dir: PathBuf,
    workspace: Option<PathBuf>,
    roots: Vec<PathBuf>,
    user: PathBuf,
    /// The switch "takes work" (USE-004); a file that does not read counts as off.
    takes_work: bool,
}

#[cfg(unix)]
impl Policy {
    #[must_use]
    pub fn read(home: &Home, user: PathBuf) -> Self {
        let settings = read_settings(home).unwrap_or(Settings {
            ceiling: Mode::Plan,
            ..Settings::default()
        });
        let workspace = crate::runtime::thread_sync::workspace(home).map(|permit| permit.path);
        let sharing = (workspace.is_some()
            || crate::runtime::thread_sync::transcripts_enabled(home))
        .then(|| UsageSettings::read(home).ok())
        .flatten()
        .filter(|settings| !settings.off);
        let roots = settings
            .allowed_folders
            .iter()
            .filter(|path| real(path).as_ref() == Some(path))
            .cloned()
            .collect();
        Self {
            dir: home.dir().to_owned(),
            settings,
            sharing,
            workspace,
            roots,
            user,
            takes_work: crate::work_switch::is_on(home.dir()).unwrap_or(false),
        }
    }

    #[must_use]
    pub const fn starts_enabled(&self) -> bool {
        self.settings.threads
    }

    #[must_use]
    pub const fn ceiling(&self) -> Mode {
        self.settings.ceiling
    }

    #[must_use]
    pub fn publishable(&self, folder: &Path) -> bool {
        if self
            .workspace
            .as_deref()
            .is_some_and(|root| folder != root && !projects::registered(&self.dir, root, folder))
        {
            return false;
        }
        self.sharing
            .as_ref()
            .is_some_and(|settings| shared_repository(&self.user, folder, settings).is_some())
    }

    /// Locally configured bindings between a hub project and its installed provider pair.
    #[must_use]
    pub fn configured_targets(&self) -> Vec<Target> {
        let mut offered = self.targets(self.settings.targets.iter().cloned());
        let roots: std::collections::BTreeSet<_> = offered
            .iter()
            .filter(|target| self.creation_root(target))
            .map(|target| target.folder.clone())
            .collect();
        let locations = roots.iter().flat_map(|root| {
            projects::locations(&self.dir, root)
                .into_iter()
                .chain(self.browse(root))
                .map(move |path| (root, path))
        });
        let parents = offered.clone();
        for (root, folder) in locations.take(24) {
            for parent in parents.iter().filter(|t| &t.folder == root) {
                let child = Target {
                    folder: folder.clone(),
                    ..parent.clone()
                };
                if self.eligible(&folder, parent.program).is_ok() && !offered.contains(&child) {
                    offered.push(child);
                }
            }
        }
        offered
    }

    /// Return only complete pairs from the inventory passed by the local publisher.
    #[must_use]
    pub fn targets(&self, candidates: impl IntoIterator<Item = Target>) -> Vec<Target> {
        if !self.starts_enabled() {
            return Vec::new();
        }
        candidates
            .into_iter()
            .filter_map(|mut target| {
                target.folder = real(&target.folder)?;
                target.folder.to_str()?;
                (!target.project.is_nil() && self.eligible(&target.folder, target.program).is_ok())
                    .then_some(target)
            })
            .collect()
    }

    /// Recheck the exact offered project, canonical folder and program.
    ///
    /// # Errors
    /// The fixed local refusal explaining why the pair cannot start.
    pub fn check_launch(
        &self,
        project: Uuid,
        launch: &LaunchParameters,
        targets: &[Target],
    ) -> Result<Mode, Refusal> {
        if !launch.permitted_route() {
            return Err(Refusal::ProgramNotPermitted);
        }
        self.eligible(&launch.folder, launch.program)?;
        if !targets.iter().any(|target| {
            target.project == project
                && (target.folder == launch.folder
                    || (self.creation_root(target)
                        && (projects::registered(&self.dir, &target.folder, &launch.folder)
                            || self.existing(target, &launch.folder))))
                && target.program == launch.program
        }) {
            return Err(Refusal::TargetUnavailable);
        }
        if launch.unattended && !self.takes_work {
            return Err(Refusal::SwitchOff);
        }
        if launch.session.is_some() && !self.continues(launch) {
            return Err(Refusal::SessionUnknown);
        }
        // A resumed Codex thread takes no server (TH209), and a lead never starts with no tools.
        if launch.tools.is_some() && launch.session.is_some() && launch.program == Program::Codex {
            return Err(Refusal::ProgramNotPermitted);
        }
        let mode = lower(launch.access, self.ceiling());
        if mode == Mode::Plan && launch.program != Program::ClaudeCode {
            return Err(Refusal::ProgramNotPermitted);
        }
        Ok(mode)
    }

    /// The session of `launch` is in the list of this computer for its program, its folder made
    /// real is `folder`, and its program can resume it (K10 Section 6.5, TH209). Only the list of
    /// this computer names a session; the hub never names a path.
    fn continues(&self, launch: &LaunchParameters) -> bool {
        let (Some(session), Some(settings)) = (&launch.session, &self.sharing) else {
            return false;
        };
        crate::threads::runner::record::Routes::read(&self.dir).is_ok_and(|routes| {
            routes.allows(
                program_name(launch.program),
                session.as_str(),
                launch.local_model.as_deref(),
            )
        }) && launch.session_start(Uuid::nil()).is_some()
            && listed_folder(
                &self.user,
                settings,
                program_name(launch.program),
                session.as_str(),
            )
            .and_then(|folder| real(&folder))
            .is_some_and(|folder| folder == launch.folder)
    }

    #[must_use]
    pub fn permitted_folder(&self, folder: &Path) -> bool {
        real(folder).as_deref() == Some(folder)
            && self.roots.iter().any(|root| folder.starts_with(root))
    }

    fn eligible(&self, folder: &Path, program: Program) -> Result<(), Refusal> {
        if !self.starts_enabled() {
            return Err(Refusal::ThreadsOff);
        }
        if !matches!(program, Program::ClaudeCode | Program::Codex) {
            return Err(Refusal::ProgramNotPermitted);
        }
        if !self.permitted_folder(folder) {
            return Err(Refusal::FolderNotPermitted);
        }
        if !self.publishable(folder) {
            return Err(Refusal::TargetUnavailable);
        }
        Ok(())
    }
}

/// The name of `program` in the list of sessions (K8 Section 13).
#[cfg(unix)]
const fn program_name(program: Program) -> &'static str {
    match program {
        Program::ClaudeCode => "claude_code",
        Program::Codex => "codex",
        Program::Grok => "grok",
        Program::Copilot => "copilot",
        Program::Opencode => "opencode",
    }
}

#[cfg(unix)]
fn read_settings(home: &Home) -> Option<Settings> {
    read_file(home.dir()).ok()
}

/// The settings as the file holds them; no file gives the defaults (each switch off).
///
/// # Errors
/// [`SettingsError`] when the file is not private or does not read as settings.
pub(crate) fn read_file(dir: &Path) -> Result<Settings, SettingsError> {
    match private_file::read(&dir.join(SETTINGS))? {
        Some(bytes) => serde_json::from_slice(&bytes).map_err(|_| SettingsError::Unreadable),
        None => Ok(Settings::default()),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{0}")]
    File(#[from] private_file::PrivateFileError),
    #[error("the settings file {SETTINGS} does not read as settings; nothing was changed")]
    Unreadable,
}

pub(super) fn real(folder: &Path) -> Option<PathBuf> {
    if !folder.is_absolute() {
        return None;
    }
    let real = folder.canonicalize().ok()?;
    real.is_dir().then_some(real)
}

#[cfg(unix)]
pub(super) fn lower(left: Mode, right: Mode) -> Mode {
    let rank = |mode| match mode {
        Mode::Plan => 0,
        Mode::Ask => 1,
        Mode::AcceptEdits => 2,
        Mode::FullAccess => 3,
    };
    if rank(left) <= rank(right) {
        left
    } else {
        right
    }
}

#[cfg(all(unix, test))]
mod tests;
