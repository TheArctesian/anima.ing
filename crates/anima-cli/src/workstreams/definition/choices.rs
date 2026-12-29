//! The level and the branches of the workstream flags, and their K1 values.

use std::str::FromStr;

use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(super) enum LevelArg {
    Propose,
    Work,
    FullAuto,
}

impl LevelArg {
    pub(super) const fn k1(self) -> &'static str {
        match self {
            Self::Propose => "PROPOSE",
            Self::Work => "WORK",
            Self::FullAuto => "FULL_AUTO",
        }
    }
}

/// `REPOSITORY:BRANCH:METHOD[:own]`. A branch of Git never holds a colon.
#[derive(Clone, Debug)]
pub(super) struct MergeArg {
    repository: String,
    branch: String,
    method: &'static str,
    own: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("write it as REPOSITORY-ID:BRANCH:METHOD, with the method merge, squash or rebase")]
pub(super) struct NotAMerge;

impl FromStr for MergeArg {
    type Err = NotAMerge;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = text.split(':').collect();
        let (repository, branch, method, own) = match parts[..] {
            [repository, branch, method] => (repository, branch, method, false),
            [repository, branch, method, "own"] => (repository, branch, method, true),
            _ => return Err(NotAMerge),
        };
        let method = match method {
            "merge" => "MERGE",
            "squash" => "SQUASH",
            "rebase" => "REBASE",
            _ => return Err(NotAMerge),
        };
        Ok(Self {
            repository: repository.to_owned(),
            branch: branch.to_owned(),
            method,
            own,
        })
    }
}

impl MergeArg {
    pub(super) fn k1(&self) -> Value {
        json!({ "repositoryId": self.repository, "branch": self.branch, "method": self.method,
            "ownProcedure": self.own })
    }
}
