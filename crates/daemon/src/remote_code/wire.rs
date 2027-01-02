//! The K10 agent-thread claim, dispatch and evidence bodies.

use std::path::PathBuf;

use agent_threads::drive::{Mode, Program, SessionStart};
use chrono::{DateTime, Utc};
use daemon_core::{
    agent_usage::is_session_id,
    wire::{Lease, Limits},
};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchParameters {
    pub launch: Uuid,
    pub account: Uuid,
    pub program: Program,
    pub folder: PathBuf,
    pub access: Mode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_source: Option<Uuid>,
    /// The session of the program that this start continues (K10 Section 6.5, R-770).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionId>,
    /// A start by an API key or a declared agent: it also needs the switch "takes work"
    /// (OD-THR150 B).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unattended: bool,
    /// The tools that the program gets from the hub (K10 Section 6.5 E). A reservation keeps it, so
    /// a launch that is recovered never starts with no tools.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_tools"
    )]
    pub tools: Option<ThreadTools>,
}

/// The tools of the hub that a thread can get. Any other value does not read, so the item is
/// refused as a whole, as for a member that is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreadTools {
    /// Those of the lead of a workstream.
    Workstream,
}

fn present_tools<'de, D: Deserializer<'de>>(decoder: D) -> Result<Option<ThreadTools>, D::Error> {
    ThreadTools::deserialize(decoder).map(Some)
}

impl LaunchParameters {
    pub(crate) fn valid_route(&self) -> bool {
        if let Some(source) = self.shared_source {
            return !source.is_nil()
                && !self.unattended
                && self.session.is_none()
                && self.access == Mode::Ask
                && self.local_model.is_none();
        }
        self.local_model.as_ref().is_none_or(|id| {
            self.access == Mode::Ask
                && (!self.unattended || self.session.is_none())
                && valid_local_model(id)
        })
    }

    // Recheck local consent at preparation and dispatch, including unattended starts.
    #[cfg(unix)]
    pub(crate) fn permitted_route(&self) -> bool {
        self.valid_route()
            && self
                .local_model
                .as_deref()
                .is_none_or(|id| anima_cli::model_address::agent::direct::target(id).is_some())
    }

    /// How the program starts its session: a new one named by the runner, or the session that
    /// this start continues. Claude Code resumes by `--resume <id>` (TH10 Section 2.4), so its
    /// session must be a UUID; `None` refuses any other. A Codex thread is named on the pipe
    /// (`thread/resume`), so its process starts as for a new thread.
    #[must_use]
    pub fn session_start(&self, runner: Uuid) -> Option<SessionStart> {
        match (&self.session, self.program) {
            (None, _) | (Some(_), Program::Codex) => Some(SessionStart::New(runner)),
            (Some(session), Program::ClaudeCode) => Uuid::try_parse(session.as_str())
                .ok()
                .map(SessionStart::Resume),
            (Some(_), Program::Grok | Program::Copilot | Program::Opencode) => None,
        }
    }
}

/// The identifier of a session in its program: 1 to 64 bytes of `[0-9A-Za-z_-]` (K8 Section
/// 13.1). A value that breaks the rule does not read, so the item is refused as a whole.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct SessionId(String);

impl SessionId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for SessionId {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        let text = String::deserialize(decoder)?;
        if is_session_id(&text) {
            Ok(Self(text))
        } else {
            Err(serde::de::Error::custom("not a session identifier"))
        }
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum WorkType {
    AgentThread,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum WorkKind {
    Person,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimedLaunch {
    pub id: Uuid,
    #[serde(rename = "type")]
    work_type: WorkType,
    kind: WorkKind,
    pub attempt: u32,
    pub lease: Lease,
    limits: Limits,
    pub project: Uuid,
    pub parameters: LaunchParameters,
}

impl ClaimedLaunch {
    #[must_use]
    pub fn valid(&self) -> bool {
        self.work_type == WorkType::AgentThread
            && self.kind == WorkKind::Person
            && !self.id.is_nil()
            && !self.project.is_nil()
            && self.parameters.valid_route()
            && !self.parameters.launch.is_nil()
            && !self.parameters.account.is_nil()
            && self.attempt == 1
            && self.limits
                == (Limits {
                    seconds: 120,
                    idle_seconds: 0,
                    memory_bytes: 0,
                    disk_bytes: 0,
                    orphan_seconds: 0,
                })
    }
}

/// The device account comes from authenticated enrollment or claim context.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Owner {
    pub device: Uuid,
    pub account: Uuid,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DispatchRequest {
    pub device: Uuid,
    pub launch: Uuid,
    pub work: Uuid,
    pub attempt: u32,
    pub runner: Uuid,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Granted {
    pub(crate) authorization: Uuid,
    pub(crate) valid_until: DateTime<Utc>,
    pub(crate) remaining_ms: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotCreated {
    Refused,
    Failed,
    Stopped,
    Expired,
}

#[derive(Serialize)]
pub struct Evidence {
    pub device: Uuid,
    pub launch: Uuid,
    pub work: Uuid,
    pub attempt: u32,
    #[serde(flatten)]
    pub outcome: EvidenceOutcome,
}

#[derive(Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum EvidenceOutcome {
    Created {
        thread: Uuid,
        cause: (),
        #[serde(skip_serializing_if = "Option::is_none")]
        publication: Option<Publication>,
    },
    NotCreated {
        cause: NotCreated,
    },
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Publication {
    Withdrawn,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchReceipt {
    pub launch: Uuid,
    pub state: String,
    pub cause: Option<String>,
    pub thread: Option<Uuid>,
    pub binding: String,
    pub first_command: Uuid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Commands {
    pub(crate) commands: Vec<super::command::Delivered>,
}

#[derive(Serialize)]
pub struct ControlUpload<'a> {
    pub device: Uuid,
    pub launch: Uuid,
    pub runner: Uuid,
    pub offer: &'a super::command::Offer,
}

pub(super) fn valid_local_model(id: &str) -> bool {
    daemon_core::wire::SessionReference::valid_local_model(id)
}

#[test]
fn remote_model_ids_require_canonical_custom_ports() {
    assert!(valid_local_model("@ollama/fixture:7b"));
    assert!(valid_local_model("@lmstudio/org/model"));
    assert!(valid_local_model("@local/8080/org/model"));
    assert!(valid_local_model("@local/65535/org/model:tag"));
    for bad in [
        "80/model",
        "1234/model",
        "11434/model",
        "08080/model",
        "+8080/model",
        "65536/model",
        "8080/",
        "8080/http://host",
        "8080/secret@host",
        "localhost/model",
    ] {
        assert!(!valid_local_model(&format!("@local/{bad}")), "{bad}");
    }
}
