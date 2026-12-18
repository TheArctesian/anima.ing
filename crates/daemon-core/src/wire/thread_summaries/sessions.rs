//! The agent sessions of a node: their references in the push, and the read of one session's
//! content, which the hub passes through and keeps nowhere (K8 Section 13, TH200).
//!
//! Every body here comes from a device the hub does not trust: the checks are pure and take the
//! read they answer as a parameter. [`SessionContent`] has no `Debug`, so its text cannot reach
//! a log by a format string (LOG-007).

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::entries::ThreadEntry;
use crate::agent_usage::{Source, is_repository, is_session_id};

/// The most references one list holds: the newest by activity when the node has more.
pub const MOST_SESSION_REFERENCES: usize = 256;
/// The most entries one answer to a read holds.
pub const MOST_SESSION_ENTRIES: usize = 64;
/// The most reads one answer of `POST /daemon/v1/sessions/reads` holds.
pub const MOST_SESSION_READS: usize = 4;
/// The body limit of `POST /daemon/v1/sessions/content`: 64 entries of 32 KiB and their frame.
pub const MAX_SESSION_CONTENT: usize = 2 * 1024 * 1024 + 64 * 1024;

const MAX_REVISION: i64 = (1 << 53) - 1;
const MAX_TITLE_CHARS: usize = 80;

/// The `sessionReferences` member of a `Batch`: the whole list of the node's sessions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferences {
    pub revision: i64,
    pub sessions: Vec<SessionReference>,
}

/// One session of the node: who runs it and when, never what was said in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionReference {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_model: Option<String>,
    pub program: String,
    /// The identifier of the session in its program.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
}

/// The `sessionReferences` member of the hub's `Accepted`: the revision the hub holds now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferencesReceipt {
    pub revision: i64,
}

/// The body of `POST /daemon/v1/sessions/reads`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReadsPoll {
    pub device: Uuid,
}

/// The `200` answer of `POST /daemon/v1/sessions/reads`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReads {
    pub reads: Vec<SessionRead>,
}

/// One read a person asked for: the session, and the sequence after which to give entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRead {
    pub read: Uuid,
    pub program: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

/// Whether the node had the session it was asked for, and lets its content leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionContentState {
    Read,
    Gone,
    /// The switch of OD-THR19 is off on the node: its content stays there (R-769).
    NotShared,
}

/// The body of `POST /daemon/v1/sessions/content`: the answer to one read.
#[derive(Clone, Serialize, Deserialize)]
pub struct SessionContent {
    pub device: Uuid,
    pub read: Uuid,
    pub state: SessionContentState,
    #[serde(default)]
    pub entries: Vec<ThreadEntry>,
    #[serde(default)]
    pub more: bool,
}

impl SessionReferences {
    /// K8 Section 13.1: the revision, the count, no two rows of one session, each row valid.
    #[must_use]
    pub fn fits(&self) -> bool {
        let mut seen = BTreeSet::new();
        (1..=MAX_REVISION).contains(&self.revision)
            && self.sessions.len() <= MOST_SESSION_REFERENCES
            && self
                .sessions
                .iter()
                .all(|row| row.fits() && seen.insert((row.program.as_str(), row.id.as_str())))
    }
}

impl SessionReference {
    /// Direct runtime identifiers accepted for remote resumes.
    #[must_use]
    pub fn valid_local_model(id: &str) -> bool {
        let Some((runtime, rest)) = id.split_once('/') else {
            return false;
        };
        let name = match runtime {
            "@ollama" | "@lmstudio" => rest,
            "@local" => {
                let Some((field, name)) = rest.split_once('/') else {
                    return false;
                };
                let Ok(port) = field.parse::<u16>() else {
                    return false;
                };
                // This checks syntax only. The executing node checks its own trusted ports.
                if port < 1024
                    || matches!(port, 1234 | 11434)
                    || port.to_string() != field
                    || name.contains("://")
                {
                    return false;
                }
                name
            }
            _ => return false,
        };
        id.len() <= 255
            && name
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._:/-".contains(&b))
    }

    fn fits(&self) -> bool {
        Source::parse(&self.program).is_some()
            && is_session_id(&self.id)
            && self
                .local_model
                .as_deref()
                .is_none_or(Self::valid_local_model)
            && self.repository.as_deref().is_none_or(is_repository)
            && self.title.chars().count() <= MAX_TITLE_CHARS
            && !self.title.chars().any(char::is_control)
            && self.started_at <= self.activity_at
    }
}

impl SessionContent {
    /// K8 Section 13.2, for a read that asked for the entries after `after`: at most
    /// [`MOST_SESSION_ENTRIES`], each a valid entry, sequences strictly increasing and past
    /// `after`, and nothing at all for a session the node no longer has or does not share.
    #[must_use]
    pub fn fits(&self, after: Option<i64>) -> bool {
        let floor = after.unwrap_or(0);
        let empty_unless_read = match self.state {
            SessionContentState::Read => true,
            SessionContentState::Gone | SessionContentState::NotShared => {
                self.entries.is_empty() && !self.more
            }
        };
        empty_unless_read
            && self.entries.len() <= MOST_SESSION_ENTRIES
            && self.entries.iter().all(ThreadEntry::fits)
            && self
                .entries
                .first()
                .is_none_or(|first| first.sequence > floor)
            && self
                .entries
                .windows(2)
                .all(|pair| pair[0].sequence < pair[1].sequence)
    }
}

/// The sequence of a read's `after`: decimal digits only, 0 to 2⁵³ − 1.
#[must_use]
pub fn after_sequence(text: &str) -> Option<i64> {
    if text.is_empty() || text.len() > 16 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>()
        .ok()
        .filter(|sequence| (0..=MAX_REVISION).contains(sequence))
}
