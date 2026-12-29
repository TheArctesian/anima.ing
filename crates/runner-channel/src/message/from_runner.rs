//! The messages from the runner to the hub (K12 Section 5.2).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{
    login::{LoginDone, LoginStep},
    values::{
        Cleaned, Code, Egress, InstallOutcome, Limits, Program, ProgramVersion, RunState, Version,
    },
};
use crate::{
    proof::{Nonce, Proof, base64_bytes},
    secret::{SignIn, sign_in_base64},
};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hello {
    #[serde(with = "base64_bytes")]
    pub proof: Proof,
    #[serde(with = "base64_bytes")]
    pub nonce: Nonce,
    pub protocol: u32,
    pub runner_version: Version,
}

/// One run that the runner holds, in `ready`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyRun {
    pub run: Uuid,
    pub state: RunState,
    pub last_sequence: u64,
}

/// The state of the runner (K12 Section 5.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ready {
    pub protocol: u32,
    pub runner_version: Version,
    pub catalogue: Vec<ProgramVersion>,
    pub installed: Vec<ProgramVersion>,
    pub slots: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub persistent_workspaces: bool,
    #[serde(default)]
    pub limits: Option<Limits>,
    pub egress: Egress,
    pub runs: Vec<ReadyRun>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Installed {
    pub request: Uuid,
    pub program: Program,
    pub version: Version,
    pub outcome: InstallOutcome,
    #[serde(default)]
    pub cause: Option<Code>,
    /// The `https` address of the script of the recipe, absent when the catalogue has no recipe
    /// of the program (BOT-062). A public value of the catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The SHA-256 of that script, 64 lower-case hexadecimal digits; absent with `source`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    pub run: Uuid,
    pub state: RunState,
    #[serde(default)]
    pub cause: Option<Code>,
}

/// A batch of the events of a run (K8 Section 4.2). The hub checks the entries with the code of
/// K8; they hold the work of the run, so they are never logged.
#[derive(Serialize, Deserialize)]
pub struct Events {
    pub run: Uuid,
    pub sequence: u64,
    pub summary: Value,
    pub entries: Vec<Value>,
}

#[derive(Serialize, Deserialize)]
pub struct Offer {
    pub run: Uuid,
    pub offer: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResult {
    pub id: Uuid,
    pub outcome: Code,
    #[serde(default)]
    pub cause: Option<Code>,
}

/// A login file that changed during a run (K12 Section 8.2).
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refresh {
    pub run: Uuid,
    pub program: Program,
    /// The revision that the run holds: the one of `start`, or of its last `kept` refresh.
    pub copy: u64,
    #[serde(with = "sign_in_base64")]
    pub sign_in: SignIn,
    /// The read at the end of the run: the hub takes it once, also within four minutes of the
    /// refresh before it (K12 Section 8.2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last: bool,
}

/// What the clean-up of a run did (K12 Section 7.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cleanup {
    pub home: Cleaned,
    pub workspace: Cleaned,
    pub sign_in: Cleaned,
}

/// The end of a run (K12 Section 7.6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    pub outcome: Code,
    #[serde(default)]
    pub cause: Option<Code>,
    pub seconds: u64,
    pub cleanup: Cleanup,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ended {
    pub run: Uuid,
    pub result: RunResult,
}

/// One message from the runner. Its `Debug` shows the type and the run only (LOG-007).
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FromRunner {
    Hello(Hello),
    Ready(Box<Ready>),
    Installed(Installed),
    State(State),
    Events(Events),
    Offer(Offer),
    CommandResult(CommandResult),
    Refresh(Refresh),
    Ended(Ended),
    LoginStep(LoginStep),
    LoginDone(LoginDone),
    Ping,
    Pong,
}

impl FromRunner {
    /// The run that the message names, if any. A `commandResult` names its command only.
    #[must_use]
    pub fn run(&self) -> Option<Uuid> {
        match self {
            Self::State(state) => Some(state.run),
            Self::Events(events) => Some(events.run),
            Self::Offer(offer) => Some(offer.run),
            Self::Refresh(refresh) => Some(refresh.run),
            Self::Ended(ended) => Some(ended.run),
            _ => None,
        }
    }
}
