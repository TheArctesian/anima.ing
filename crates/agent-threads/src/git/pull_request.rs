//! One existing GitHub pull request deliberately linked to a registered worktree.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    /// The GitHub repository's owner and name.
    pub repository: String,
    pub branch: String,
    pub commit: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// The project repository ID from K1.
    pub project_repository: String,
    pub number: u32,
    pub expected: Head,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "pr", rename_all = "snake_case")]
pub enum Operation {
    Read {
        /// The inbox avoids loading Git when there is no recorded link.
        #[serde(default)]
        only_if_linked: bool,
    },
    Attach {
        link: Link,
    },
    Detach {
        expected: Head,
        number: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    pub head: Head,
    pub linked: Option<Link>,
}
