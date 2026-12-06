//! Local person-side checkpoint comments and delivery rounds (TH43, THR-219).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ViewScope;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Old,
    New,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundState {
    Queued,
    Received,
    Uncertain,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    pub id: Uuid,
    pub path: String,
    pub side: Side,
    pub original_line: u32,
    pub line: Option<u32>,
    pub text: String,
    pub round: Option<u32>,
    pub state: Option<RoundState>,
    pub handled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewRequest {
    pub thread: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub review: ReviewAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReviewAction {
    Add(NewComment),
    Remove { id: Uuid },
    SetHandled { id: Uuid, handled: bool },
    Send(ReviewSend),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewComment {
    pub id: Uuid,
    pub scope: ViewScope,
    pub path: String,
    pub proof: String,
    pub patch: String,
    pub side: Side,
    pub line: u32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSend {
    pub id: Uuid,
    pub scope: ViewScope,
    pub message: String,
    pub notes: Vec<Uuid>,
}
