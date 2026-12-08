//! Person-side changes of a registered local worktree (TC7 W4).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Changes, Checkpoint, Scope};

mod comments;
pub use comments::{
    Comment, NewComment, ReviewAction, ReviewRequest, ReviewSend, RoundState, Side,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub thread: Uuid,
    pub scope: Scope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_end: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullRequest {
    pub thread: Uuid,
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
    Ready {
        turns: Vec<u32>,
        changes: Changes,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checkpoint: Option<Checkpoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        viewed: Vec<Viewable>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        comments: Vec<Comment>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        commentable: bool,
    },
    Refused {
        why: Refusal,
    },
}

/// Which checkpoint diff a person's Viewed mark belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scope", rename_all = "snake_case", deny_unknown_fields)]
pub enum ViewScope {
    Thread,
    Turn { turn: u32 },
}

impl ViewScope {
    #[must_use]
    pub const fn of(scope: Scope) -> Option<Self> {
        match scope {
            Scope::Thread => Some(Self::Thread),
            Scope::Turn { turn } if turn > 0 => Some(Self::Turn { turn }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewState {
    Unviewed,
    Viewed,
    Changed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewable {
    pub path: String,
    pub state: ViewState,
    pub proof: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewRequest {
    pub thread: Uuid,
    pub scope: ViewScope,
    pub path: String,
    pub proof: String,
    pub viewed: bool,
}
