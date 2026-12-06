//! Read-only desktop workspace access to an explicitly selected registered repository.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub thread: Uuid,
    #[serde(flatten)]
    pub read: Read,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "read", rename_all = "snake_case", deny_unknown_fields)]
pub enum Read {
    List,
    Files {
        repository: String,
        query: String,
        most: usize,
    },
    File {
        repository: String,
        path: String,
    },
    Changes {
        repository: String,
    },
    Search {
        repository: String,
        query: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repository {
    /// The exact name in this thread's worktree registry.
    pub name: String,
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub path: String,
    pub line: usize,
    pub excerpt: String,
}
