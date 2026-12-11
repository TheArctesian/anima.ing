//! What the GitHub provider hands the Projects intake (PRJ-016, PRO-003).

use chrono::{DateTime, Utc};
use serde_json::Value;

/// A repository as GitHub lists it. The subject key is `full_name` and follows a rename;
/// `external_id` is GitHub's numeric repository id and never changes (PRJ-016).
#[derive(Clone, Debug, PartialEq)]
pub struct Repository {
    pub external_id: String,
    pub full_name: String,
    pub html_url: String,
    pub default_branch: Option<String>,
    pub private: bool,
    pub archived: bool,
    pub fork: bool,
    pub description: Option<String>,
    pub pushed_at: Option<DateTime<Utc>>,
    /// The entry as GitHub sent it, without U+0000 (SRC-011).
    pub original: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Tree,
    Deployments,
}

/// The order is the order of the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SignKind {
    WranglerConfig,
    VercelJson,
    VercelDeployment,
    Dockerfile,
    ComposeFile,
    TauriConf,
}

/// `path` is `None` for a deployment record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign {
    pub kind: SignKind,
    pub path: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    Repository(Repository),
    /// Emitted once, when the listing is complete: every repository the connection can see.
    Listed {
        external_ids: Vec<String>,
    },
    /// The tip date and reachable commits of the default branch.
    History {
        external_id: String,
        branch: String,
        last_commit_at: Option<DateTime<Utc>>,
        commit_count: Option<i32>,
    },
    /// All signs of one origin for one repository. Replaces what was stored for that origin.
    Signs {
        external_id: String,
        origin: Origin,
        signs: Vec<Sign>,
    },
    /// The copy of a repository's custom social preview: `Some` sets it, `None` deletes it
    /// (PRO-074).
    Preview {
        external_id: String,
        image: Option<Image>,
    },
}

/// An image whose first bytes are those of its media type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`.
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}
