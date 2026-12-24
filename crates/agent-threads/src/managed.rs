//! Managed Code delivery shared by the hub, node broker and local execution owner.
//! Identities name authorization subjects; they are never credentials by themselves.
use crate::{
    control::{Action, Outcome},
    drive::Program,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod models;
pub mod preview;
pub mod provider_login;
pub mod servers;
pub mod workspace;

/// The abstract Unix socket name of the managed runner's root owner ingress inside one workspace
/// network namespace. An abstract name has no file that a process of the runner's user could
/// remove or replace: while the runner holds it, a second bind fails.
pub const RUNNER_OWNER_NAME: &str = "ing.anima.runner-owner";

pub const MAX_COMMAND_BYTES: usize = 48 * 1024;
pub const MAX_POLL_BYTES: usize = 1_100_000;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub request: Uuid,
    pub workspace: Uuid,
    pub generation: u64,
    pub principal: Uuid,
    pub action: Action,
}

fn valid_files(ids: &[Uuid]) -> bool {
    ids.len() <= crate::control::attach::MOST_ATTACHMENTS
        && ids
            .iter()
            .enumerate()
            .all(|(index, id)| !id.is_nil() && !ids[..index].contains(id))
}

fn valid_part(data: &str) -> bool {
    !data.is_empty()
        && data.len() <= 44 * 1024
        && data.len().is_multiple_of(4)
        && data
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

impl Command {
    #[must_use]
    pub fn is_upload(&self) -> bool {
        matches!(
            self.action,
            Action::Attach { .. } | Action::AttachMore { .. } | Action::Unattach { .. }
        )
    }

    #[must_use]
    pub fn uses_files(&self) -> bool {
        self.is_upload()
            || matches!(&self.action, Action::Start {attachments,..} | Action::Send {attachments,..} if !attachments.is_empty())
    }

    #[must_use]
    pub fn fits(&self) -> bool {
        if self.request.is_nil()
            || self.workspace.is_nil()
            || self.principal.is_nil()
            || !(1..=9_007_199_254_740_991).contains(&self.generation)
            || !serde_json::to_vec(self).is_ok_and(|bytes| bytes.len() <= MAX_COMMAND_BYTES)
        {
            return false;
        }
        self.valid_action()
    }

    fn valid_action(&self) -> bool {
        match &self.action {
            Action::Models => true,
            Action::Start {
                program,
                folder,
                provider_address,
                program_path,
                draft,
                attachments,
                worktree,
                base,
                ..
            } => {
                matches!(program, Program::Codex | Program::ClaudeCode)
                    && folder == std::path::Path::new("/home/agent/workspace")
                    && provider_address.is_none()
                    && program_path.is_none()
                    && match draft {
                        Some(key) => {
                            !key.is_nil() && !attachments.is_empty() && valid_files(attachments)
                        }
                        None => attachments.is_empty(),
                    }
                    && !worktree
                    && base.is_none()
            }
            Action::Send {
                thread,
                attachments,
                skills,
                ..
            } => !thread.is_nil() && valid_files(attachments) && skills.is_empty(),
            Action::Attach {
                thread,
                name,
                mime,
                size,
                bytes,
                ..
            } => {
                !thread.is_nil()
                    && !name.is_empty()
                    && name.len() <= crate::control::attach::MOST_NAME_BYTES
                    && mime.len() <= 128
                    && *size > 0
                    && *size <= crate::control::attach::most_bytes(mime)
                    && valid_part(bytes)
            }
            Action::AttachMore {
                thread,
                attachment,
                bytes,
            } => !thread.is_nil() && !attachment.is_nil() && valid_part(bytes),
            Action::Unattach { thread, attachment } => !thread.is_nil() && !attachment.is_nil(),
            Action::Answer {
                thread, request, ..
            } => !thread.is_nil() && !request.is_nil(),
            Action::Interrupt { thread } | Action::Stop { thread } => !thread.is_nil(),
            _ => false,
        }
    }
}

impl Command {
    /// Results are restricted to the mutation's own response, never a transcript or account dump.
    #[must_use]
    pub fn accepts(&self, outcome: &Outcome) -> bool {
        match (outcome, &self.action) {
            (Outcome::Models { models, programs }, Action::Models) => {
                programs.is_empty() && models::valid(models)
            }
            (Outcome::Started { thread, folder }, Action::Start { .. }) => {
                *thread == self.request && folder == std::path::Path::new("/home/agent/workspace")
            }
            (Outcome::Attached { id, received }, Action::Attach { size, .. }) => {
                !id.is_nil() && *received > 0 && received <= size
            }
            (Outcome::Attached { id, received }, Action::AttachMore { attachment, .. }) => {
                id == attachment
                    && *received > 0
                    && *received <= crate::control::attach::MOST_FILE_BYTES
            }
            (Outcome::Refused { .. }, _)
            | (Outcome::Stopped { .. }, Action::Stop { .. })
            | (
                Outcome::Ok,
                Action::Unattach { .. }
                | Action::Send { .. }
                | Action::Answer { .. }
                | Action::Interrupt { .. }
                | Action::Stop { .. },
            ) => true,
            _ => false,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    pub workspace: Uuid,
    pub generation: u64,
    pub ready: bool,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub request: Uuid,
    pub workspace: Uuid,
    pub generation: u64,
    pub principal: Uuid,
    pub result: Option<Outcome>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Poll {
    pub device: Uuid,
    /// Complete bounded inventory; missing workspaces cease being ready.
    pub workspaces: Vec<Offer>,
    pub reports: Vec<Report>,
}

impl Poll {
    #[must_use]
    pub fn fits(&self) -> bool {
        !self.device.is_nil()
            && self.workspaces.len() <= 128
            && self.reports.len() <= 1
            && self.workspaces.iter().all(|offer| {
                !offer.workspace.is_nil() && (1..=9_007_199_254_740_991).contains(&offer.generation)
            })
            && self
                .workspaces
                .iter()
                .map(|offer| offer.workspace)
                .collect::<std::collections::HashSet<_>>()
                .len()
                == self.workspaces.len()
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    pub command: Option<Command>,
    pub valid_until: Option<chrono::DateTime<chrono::Utc>>,
    pub acknowledged: Vec<Uuid>,
}

/// Fixed local broker; only the enrolled node daemon may connect.
pub const BROKER_SOCKET: &str = "/run/anima-execution/daemon.sock";
#[derive(Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LocalRequest {
    Offers,
    OffersWithServers,
    ClosePreview {
        endpoint: Uuid,
        revision: u64,
        principal: Uuid,
    },
    /// `principal` must be the person whose command started `thread` (OS3-R16).
    Snapshot {
        workspace: Uuid,
        generation: u64,
        thread: Uuid,
        principal: Uuid,
        after: u64,
    },
    Deliver {
        command: Box<Command>,
        valid_until: chrono::DateTime<chrono::Utc>,
    },
    Status {
        workspace: Uuid,
        request: Uuid,
        principal: Uuid,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub row: ThreadSnapshot,
    pub updates: Vec<TranscriptUpdate>,
    pub current: Vec<serde_json::Value>,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ThreadSnapshot {
    pub id: Uuid,
    pub program: Program,
    pub state: crate::control::RunState,
    pub title: String,
    pub started: chrono::DateTime<chrono::Utc>,
    pub open: Vec<Uuid>,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct TranscriptUpdate {
    pub seq: u64,
    pub content: Option<serde_json::Value>,
}
