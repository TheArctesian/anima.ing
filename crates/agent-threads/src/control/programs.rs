//! What the programs of this computer last said of themselves: their accounts (THR-132) and their
//! models (TH104) and the state of each list (TH117). In the memory of the runner only. Beside
//! them, the account profiles of the programs (R-784, AU-16), which the runner keeps in its record.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::drive::{AccountFacts, Capabilities, ModelChoice, Program};

mod sign_in;
pub use sign_in::{
    LONGEST_SIGN_IN, OneTime, SignInPhase, SignInRow, SignInWith, code_ok, copilot_page,
    device_page, key_ok, page_ok,
};

/// The account of one program of this computer, as its newest report said it (THR-132). It is
/// kept in the memory of the runner only: it is not saved, logged or sent to the hub (THR-051).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccountRow {
    pub program: Program,
    #[serde(flatten)]
    pub facts: AccountFacts,
    /// The time of the newest report.
    pub at: chrono::DateTime<chrono::Utc>,
    /// The handle of the account profile whose folder the program read (R-784); absent for the
    /// usual folder of the program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
}

/// The handle of the profile of a program that uses its usual folder: no variable is set for it.
pub const USUAL: &str = "usual";
/// The most named profiles of one computer: with the usual folder of the two programs, at most
/// 8 accounts, the most that K8 Section 4 takes from one device (R-784).
pub const MAX_PROFILES: usize = 6;
/// The most bytes of a handle.
pub const MAX_HANDLE: usize = 32;
/// The most characters of a description.
pub const MAX_DESCRIPTION: usize = 120;
/// The most bytes of the path of a folder of a profile.
pub const MAX_FOLDER: usize = 1024;

/// An account profile of a program (R-784, as Gas Town has them): a handle, a description and
/// the configuration folder that the program reads when the runner names it in
/// `CLAUDE_CONFIG_DIR` or `CODEX_HOME`. The person signs in once in that folder; the runner
/// never reads, moves, links or deletes it. The usual folder of a program is the profile
/// [`USUAL`] with no `folder`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileRow {
    pub program: Program,
    pub handle: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Absent for the usual folder of the program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// A start that names no profile uses this one: one of each program.
    #[serde(default)]
    pub default: bool,
}

/// Why a profile cannot be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BadProfile {
    #[error(
        "A handle is 1 to 32 lower-case letters, digits and dashes, starts with a letter or a digit, and is not \"usual\"."
    )]
    Handle,
    #[error("A description is at most 120 characters, with no control character.")]
    Description,
    #[error("The folder must be an absolute path with no \".\" or \"..\" part.")]
    Folder,
    #[error("Only Claude Code and Codex have account profiles.")]
    Program,
    #[error("This program already has a profile with that handle or that folder.")]
    Taken,
    #[error("This computer has the most profiles: 6.")]
    Full,
}

/// Whether `handle` names a profile that can be added: 1 to [`MAX_HANDLE`] bytes of
/// `[a-z0-9-]`, a letter or a digit first, and not [`USUAL`].
#[must_use]
pub fn handle_ok(handle: &str) -> bool {
    handle.len() <= MAX_HANDLE
        && handle != USUAL
        && handle
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && handle
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

impl ProfileRow {
    /// Checks a named profile as a call or a record gives it, before it is kept.
    ///
    /// # Errors
    /// [`BadProfile`] names the first part that breaks its rule.
    pub fn check(&self) -> Result<(), BadProfile> {
        if !matches!(self.program, Program::ClaudeCode | Program::Codex) {
            return Err(BadProfile::Program);
        }
        if !handle_ok(&self.handle) {
            return Err(BadProfile::Handle);
        }
        if self.description.as_deref().is_some_and(|words| {
            words.chars().count() > MAX_DESCRIPTION || words.chars().any(char::is_control)
        }) {
            return Err(BadProfile::Description);
        }
        match self.folder.as_deref() {
            Some(folder) if folder_ok(folder) => Ok(()),
            _ => Err(BadProfile::Folder),
        }
    }

    /// The variable that names the folder of this profile to its program, with the folder;
    /// `None` for the usual folder.
    #[must_use]
    pub fn variable(&self) -> Option<(&'static str, &Path)> {
        let name = match self.program {
            Program::ClaudeCode => "CLAUDE_CONFIG_DIR",
            Program::Codex => "CODEX_HOME",
            Program::Grok | Program::Copilot | Program::Opencode => return None,
        };
        Some((name, self.folder.as_deref()?))
    }
}

/// An absolute folder of at most [`MAX_FOLDER`] bytes, not the root, written in one way only:
/// each part after the first `/` is not empty, `.` or `..`, so that one folder never passes as
/// two (`/a/./b` is `/a/b`). [`Path::components`] drops a `.` inside a path, so the text is read.
fn folder_ok(folder: &Path) -> bool {
    let Some(text) = folder.to_str() else {
        return false;
    };
    let Some(parts) = text.strip_prefix('/') else {
        return false;
    };
    text.len() <= MAX_FOLDER
        && parts
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The models of one program, as its newest thread named them (TH104). In the memory of the
/// runner only: a program names its models when one of its threads starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRow {
    pub program: Program,
    pub models: Vec<ModelChoice>,
    pub at: chrono::DateTime<chrono::Utc>,
}

/// Where the list of models of one program stands (TH117), so that a picker can say why a
/// program has no list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramState {
    pub program: Program,
    pub state: ListState,
    /// When the running ask started, or when the last ask failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the last ask failed: fixed words of the runner, with no path, token or text of the
    /// program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What the program can do in Code (THR-214); a runner of before this record names nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can: Option<Capabilities>,
    /// The program said that nobody is signed in to it on this computer (TH263).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed_out: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListState {
    /// The program gave its list.
    Listed,
    /// An ask of the program runs.
    Asking,
    /// The last ask failed; the runner asks again a minute later.
    Failed,
    /// The program is not found on this computer.
    Missing,
    /// No ask ran yet: only a call of the person starts a program to ask it.
    NotAsked,
}
