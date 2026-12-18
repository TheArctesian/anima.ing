use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::fleet) struct Owner {
    pub account: Uuid,
    pub device: Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::fleet) enum Program {
    ClaudeCode,
    Codex,
}

impl Program {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::fleet) struct Pair {
    pub project: Uuid,
    pub folder: String,
    pub program: Program,
}

impl Pair {
    pub(super) fn valid(&self) -> bool {
        self.folder.starts_with('/')
            && self.folder.len() <= 4096
            && !self.folder.contains('\0')
            && self
                .folder
                .split('/')
                .skip(1)
                .all(|part| !part.is_empty() && part != "." && part != "..")
            && !self.project.is_nil()
    }
}

/// One start through the hub. The members of Section 6.16.1 are left out of the fingerprint
/// when they are absent, so a retry of a start made before them keeps its fingerprint.
#[derive(Serialize)]
pub(in crate::fleet) struct Start {
    pub launch: Uuid,
    pub pair: Pair,
    pub access: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_source: Option<Uuid>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Uuid>,
    /// The imported session that the start continues (OD-THR149 A).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<Resume>,
    /// No person is present: an API key or a declared AI agent (OD-THR150 B).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unattended: bool,
}

/// An imported reference and the identifier of its session in its program (K10 Section 6.5 A,
/// member `session`).
#[derive(Serialize)]
pub(in crate::fleet) struct Resume {
    pub reference: Uuid,
    pub session: String,
}

impl Resume {
    fn valid(&self) -> bool {
        (1..=64).contains(&self.session.len())
            && self
                .session
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    }
}

impl Start {
    // The separate access discriminator ensures even an older hub that omits
    // local_model when claiming this row cannot start a vendor session.
    fn valid_route(&self) -> bool {
        let Some(id) = &self.local_model else {
            return matches!(
                self.access.as_str(),
                "full_access" | "accept_edits" | "ask" | "plan"
            );
        };
        self.access == "local_ask"
            && (!self.unattended || self.resume.is_none())
            && valid_local_model(id)
    }

    pub(super) fn valid(&self) -> bool {
        !self.launch.is_nil()
            && self.pair.valid()
            && self.shared_source.is_none_or(|source| {
                !source.is_nil()
                    && !self.unattended
                    && self.access == "ask"
                    && self.local_model.is_none()
                    && self.resume.is_none()
            })
            && self.valid_route()
            && !(self.access == "plan" && self.pair.program == Program::Codex)
            && super::commands::valid_prompt(&self.prompt)
            && self.resume.as_ref().is_none_or(Resume::valid)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::fleet) struct Target {
    pub native_profile: bool,
    pub device: Uuid,
    #[serde(flatten)]
    pub pair: Pair,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::fleet) struct OriginalClaim {
    pub device: Uuid,
    pub launch: Uuid,
    pub work: Uuid,
    pub attempt: u32,
}

#[derive(Deserialize)]
pub(in crate::fleet) struct Dispatch {
    #[serde(flatten)]
    pub claim: OriginalClaim,
    pub runner: Uuid,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::fleet) enum EvidenceOutcome {
    Created,
    NotCreated,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::fleet) enum PublicationUpdate {
    Withdrawn,
}

#[derive(Deserialize)]
pub(in crate::fleet) struct Evidence {
    #[serde(flatten)]
    pub claim: OriginalClaim,
    pub outcome: EvidenceOutcome,
    pub thread: Option<Uuid>,
    pub cause: Option<String>,
    pub publication: Option<PublicationUpdate>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::fleet) struct LaunchReceipt {
    pub launch: Uuid,
    pub state: &'static str,
    pub cause: Option<&'static str>,
    pub thread: Option<Uuid>,
    pub binding: &'static str,
    pub first_command: Uuid,
}

#[derive(sqlx::FromRow)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a row of agent_threads.launches: each flag is a column of its own"
)]
pub(super) struct Launch {
    #[sqlx(rename = "launch_id")]
    pub id: Uuid,
    pub work_id: Uuid,
    /// `None` exactly for a launch on the hub: the column `placement` is `hub` then
    /// (R-780).
    pub device_id: Option<Uuid>,
    pub first_command: Uuid,
    pub fingerprint: Vec<u8>,
    pub key_version: i16,
    pub project: String,
    pub folder: String,
    pub program: String,
    pub access: String,
    pub local_model: Option<String>,
    pub session: Option<String>,
    pub unattended: bool,
    pub deadline: DateTime<Utc>,
    pub claimed_at: Option<DateTime<Utc>>,
    pub lease_end: Option<DateTime<Utc>>,
    pub attempt_phase: Option<String>,
    pub runner_id: Option<Uuid>,
    pub authorization: Option<Uuid>,
    pub clock_generation: Option<Uuid>,
    pub issued_tick: Option<i64>,
    pub issued_at: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
    pub denial: Option<String>,
    pub evidence: Option<String>,
    pub admission_cause: Option<String>,
    pub publication: Option<String>,
    pub withdrawn: bool,
    pub control_closed: bool,
    pub device_removed_at: Option<DateTime<Utc>>,
    pub thread_id: Option<Uuid>,
    pub retired: bool,
}

impl Launch {
    pub(super) fn receipt(&self, now: DateTime<Utc>) -> LaunchReceipt {
        let evidence = match self.evidence.as_deref() {
            Some("created") => Some("started"),
            Some("refused") => Some("refused"),
            Some("failed") => Some("failed"),
            Some("stopped") => Some("stopped"),
            Some("expired") => Some("expired"),
            _ => None,
        };
        let state = if self.retired {
            "retired"
        } else if let Some(proven) = evidence {
            proven
        } else if self.claimed_at.is_none() {
            "queued"
        } else if self.lease_end.is_some_and(|end| end > now)
            && self
                .claimed_at
                .is_some_and(|claim| claim + super::attempt::MAX_ATTEMPT > now)
            && now < self.deadline
        {
            "claimed"
        } else {
            "reconciling"
        };
        let (binding, cause, thread) = if self.withdrawn {
            ("unavailable", Some("sharing_withdrawn"), None)
        } else if self.device_removed_at.is_some() {
            ("unavailable", Some("device_unavailable"), None)
        } else if self.control_closed {
            ("unavailable", Some("thread_ended"), None)
        } else if self.publication.as_deref() == Some("timed_out") {
            ("unavailable", Some("publication_timeout"), None)
        } else if let Some(thread) = self.thread_id {
            ("bound", None, Some(thread))
        } else {
            match evidence {
                Some(code) if code != "started" => {
                    ("unavailable", Some(self.refusal_cause(code)), None)
                }
                _ => ("waiting", None, None),
            }
        };
        LaunchReceipt {
            launch: self.id,
            state,
            cause,
            thread,
            binding,
            first_command: self.first_command,
        }
    }
    pub(super) fn refusal_cause<'a>(&self, otherwise: &'a str) -> &'a str {
        match self.admission_cause.as_deref().or(self.denial.as_deref()) {
            Some("target_unavailable") => "target_unavailable",
            Some("WORK_OFF") => "WORK_OFF",
            Some("LAUNCH_CONFLICT") => "LAUNCH_CONFLICT",
            _ => otherwise,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::fleet) struct Grant {
    pub authorization: Uuid,
    pub valid_until: DateTime<Utc>,
    pub remaining_ms: i64,
}

pub(in crate::fleet) enum DispatchDecision {
    Granted(Grant),
    Reconcile(Option<Uuid>),
    Denied(&'static str),
}

pub(in crate::fleet) fn valid_local_model(id: &str) -> bool {
    id.len() <= 255
        && id.split_once('/').is_some_and(|(runtime, model)| {
            matches!(runtime, "@ollama" | "@lmstudio")
                && model
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                && model
                    .bytes()
                    .all(|v| v.is_ascii_alphanumeric() || b"._:/-".contains(&v))
        })
}

pub(super) fn launched(request: &Start, receipt: &LaunchReceipt) -> serde_json::Value {
    let mut change =
        serde_json::json!({ "launch": receipt.launch, "action": "launch", "outcome": "queued" });
    if let Some(resume) = &request.resume {
        change["continues"] = serde_json::json!(resume.reference);
    }
    if request.unattended {
        change["unattended"] = serde_json::json!(true);
    }
    change
}
