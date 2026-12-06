//! Read-only desktop workspace access to an explicitly selected registered repository.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::git::{Scope, workspace::ViewRequest};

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
    Status {
        repository: String,
    },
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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scope: Option<Scope>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn_end: Option<u64>,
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

/// A person's Viewed mark for a patch in one explicitly named repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewedRequest {
    pub repository: String,
    pub view: ViewRequest,
}
