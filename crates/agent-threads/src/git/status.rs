//! Status and remote evidence for a worktree branch.

use serde::{Deserialize, Serialize};

use super::ChangedFile;

/// How a branch stands, as the details card shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// `None` on a detached HEAD.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
    pub is_default_branch: bool,
    pub has_remote: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_check: Option<RemoteCheck>,
    /// Where a push goes, with each credential removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    /// Commits of the branch that the default branch does not have.
    pub ahead_of_default: u32,
    pub files: Vec<ChangedFile>,
    pub additions: u32,
    pub deletions: u32,
    /// Who a commit is from (when the repository sets it) and where a push goes, each as a
    /// line to read, when it is not as the person last accepted it; a commit or a push is
    /// refused until [`super::GitAction::Trust`]. No hook of the repository runs for either.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<String>,
    /// A digest of those lines as they are now, which [`super::GitAction::Trust`] names.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub accept: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteCheck {
    pub remote: String,
    pub url: String,
    pub branch: String,
    pub local: String,
    pub commit: Option<String>,
    pub asked_at: i64,
    pub failed: bool,
    /// The commit is from Anima's own push receipt.
    pub from_anima: bool,
}
