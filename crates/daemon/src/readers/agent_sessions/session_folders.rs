//! The folders of session files: the usual folders of the programs and the folder of each account
//! profile of the runner (R-784, AU-18). Each folder is compared by its real path, with every link
//! resolved, and read once, so that no session file is counted twice. Only the `projects` folder of
//! a Claude Code configuration folder and the `sessions` folder of a Codex or Grok one are read: never a
//! credential or settings file beside them (K8 Section 4).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use agent_threads::control::{MAX_PROFILES, ProfileRow};
use agent_threads::drive::Program;
use daemon_core::agent_usage::Source;

use super::git::{Bounds, guarded};

/// The most bytes of the record of the runner that are read for its profiles; a larger record
/// gives no profile, and the usual folders are read as before.
#[cfg(unix)]
const MAX_RECORD: u64 = 8 * 1024 * 1024;

/// One folder of session files and the account profile that it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SessionFolder {
    pub source: Source,
    pub path: PathBuf,
    /// The handle of the profile; `None` for the usual folder of the program. In no log line
    /// (LOG-007).
    pub profile: Option<String>,
}

/// The record of the runner: only its profiles are read.
#[cfg(unix)]
#[derive(serde::Deserialize)]
struct RunnerRecord {
    #[serde(default)]
    profiles: Vec<ProfileRow>,
}

/// The named profiles in the record of the runner in the folder `threads`; none when the record
/// is missing, larger than [`MAX_RECORD`], does not read, or is not a file of mode 0600 of this
/// user (a record that others can write could name any folder).
#[cfg(unix)]
pub(super) fn profiles(threads: &Path) -> Vec<ProfileRow> {
    use std::io::Read as _;
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

    use crate::config::private_file::{exposed, running_user};

    let Ok(file) = super::files::open_no_link(&threads.join(crate::threads::runner::record::FILE))
    else {
        return Vec::new();
    };
    let Ok(metadata) = file.metadata() else {
        return Vec::new();
    };
    let mine = running_user()
        .is_ok_and(|user| !exposed(metadata.permissions().mode(), metadata.uid(), user));
    if !mine || metadata.len() > MAX_RECORD {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file.take(MAX_RECORD).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    serde_json::from_slice::<RunnerRecord>(&bytes).map_or_default(|record| record.profiles)
}

/// No runner keeps profiles on this system.
#[cfg(not(unix))]
pub(super) fn profiles(_threads: &Path) -> Vec<ProfileRow> {
    Vec::new()
}

/// The folders to read, the usual ones first (with the `sessions` of the configuration folder
/// `grok` of Grok, AU-20), then those of the profiles by handle. The Grok folder, and a folder of a
/// profile, is left out when it is guarded on macOS; a folder of a profile also when it breaks the
/// rule of a profile, does not exist, or is, with its links resolved, a folder already in the list.
pub(super) fn session_folders(
    bounds: &Bounds,
    grok: &Path,
    profiles: &[ProfileRow],
) -> Vec<SessionFolder> {
    let grok = grok.join("sessions");
    let mut folders = vec![
        SessionFolder {
            source: Source::ClaudeCode,
            path: bounds.home.join(".claude/projects"),
            profile: None,
        },
        SessionFolder {
            source: Source::Codex,
            path: bounds.home.join(".codex/sessions"),
            profile: None,
        },
    ];
    let grok_real = std::fs::canonicalize(&grok).ok();
    if !guarded(&grok, bounds) && !grok_real.is_some_and(|real| guarded_real(&real, bounds)) {
        folders.push(SessionFolder {
            source: Source::Grok,
            path: grok,
            profile: None,
        });
    }
    let mut seen: HashSet<PathBuf> = folders
        .iter()
        .filter_map(|folder| std::fs::canonicalize(&folder.path).ok())
        .collect();
    let mut named: Vec<&ProfileRow> = profiles
        .iter()
        .filter(|profile| profile.check().is_ok())
        .take(MAX_PROFILES)
        .collect();
    named.sort_by(|one, other| one.handle.cmp(&other.handle));
    for profile in named {
        let Some(folder) = profile_folder(profile) else {
            continue;
        };
        let Ok(real) = std::fs::canonicalize(&folder.path) else {
            continue;
        };
        let hidden = guarded(&folder.path, bounds) || guarded_real(&real, bounds);
        if !hidden && seen.insert(real) {
            folders.push(folder);
        }
    }
    folders
}

fn profile_folder(profile: &ProfileRow) -> Option<SessionFolder> {
    let folder = profile.folder.as_deref()?;
    let (source, inside) = match profile.program {
        Program::ClaudeCode => (Source::ClaudeCode, "projects"),
        Program::Codex => (Source::Codex, "sessions"),
        Program::Grok | Program::Copilot | Program::Opencode => return None,
    };
    Some(SessionFolder {
        source,
        path: folder.join(inside),
        profile: Some(profile.handle.clone()),
    })
}

/// A real path under a guarded folder of the real home folder.
fn guarded_real(real: &Path, bounds: &Bounds) -> bool {
    let resolved = Bounds {
        home: bounds.real_home,
        real_home: bounds.real_home,
        macos: bounds.macos,
    };
    guarded(real, &resolved)
}

/// Whether a session found in the folder of `profile` is counted before one found in the folder
/// of `other`: the usual folder first, then the profiles by handle, so that a session in two
/// folders (a folder copied from another) counts once.
pub(super) fn counts_first(profile: Option<&str>, other: Option<&str>) -> bool {
    profile < other
}
