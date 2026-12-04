//! Person-side changes of a registered local worktree (TC7 W4).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Changes, Scope};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub thread: Uuid,
    pub scope: Scope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    NoWorktree,
    UnknownCheckpoint,
    RecordsHeld,
    Expired,
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Outcome {
    Ready { turns: Vec<u32>, changes: Changes },
    Refused { why: Refusal },
}
