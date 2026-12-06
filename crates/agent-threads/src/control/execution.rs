//! The local runner's bounded command-attempt evidence (TH152).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandResult {
    EffectsUnconfirmed,
    ReportedSuccess,
    ReportedFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandReceipt {
    pub turn: u64,
    pub attempt: u64,
    pub result: CommandResult,
}
