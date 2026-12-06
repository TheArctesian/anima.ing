//! The person-only local call for a completed-turn fork in its own worktree.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub source_turn: String,
    pub turn_end: u64,
    pub commit: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Prepare { checkpoint: Checkpoint },
    Run { ticket: Uuid },
    Status { ticket: Uuid },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
    Prepared { ticket: Uuid },
    Creating { ticket: Uuid },
    Ready { child: Uuid },
    Unconfirmed { child: Uuid },
    Expired,
}
