//! Thread summaries carried by the daemon's metrics push (K8 Section 4, TH20).

pub(super) mod entries;
pub(super) mod marks;
pub(super) mod sessions;

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::agent_usage::{Source, is_repository};

const MOST_SUMMARIES: usize = 256;

/// The programs of a thread summary, as `PushAccepted::thread_programs` names them. A daemon sends
/// a Grok thread only to a hub that named `grok` (K8 Section 8.2): an older hub refuses the whole
/// batch.
pub const THREAD_PROGRAMS: [&str; 3] = ["claude_code", "codex", "grok"];

/// The programs of a session reference: Claude Code and Codex only (K8 Section 13).
pub(super) fn is_thread_program(text: &str) -> bool {
    matches!(
        Source::parse(text),
        Some(Source::ClaudeCode | Source::Codex)
    )
}
const MAX_REVISION: i64 = (1 << 53) - 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSummaries {
    pub count: u32,
    pub count_revision: i64,
    pub summaries: Vec<ThreadSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSummary {
    pub runner_id: Uuid,
    pub program: String,
    pub state: String,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub activity_at: DateTime<Utc>,
    pub revision: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The newest prompt of the person; absent from an older daemon (K8 Section 4.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompted_at: Option<DateTime<Utc>>,
    /// When the person settled or snoozed the thread, as the device keeps it; absent from an
    /// older daemon, empty when there is no mark (K8 Section 4.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<marks::ThreadMarks>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSummariesReceipt {
    pub count_revision: i64,
    pub summaries: Vec<ThreadSummaryReceipt>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSummaryReceipt {
    pub runner_id: Uuid,
    pub id: Uuid,
    pub revision: i64,
}

impl ThreadSummaries {
    pub(super) fn fits(&self) -> bool {
        let mut seen = BTreeSet::new();
        (1..=MAX_REVISION).contains(&self.count_revision)
            && self.summaries.len() <= MOST_SUMMARIES
            && self
                .summaries
                .iter()
                .all(|row| row.fits() && seen.insert(row.runner_id))
    }
}

impl ThreadSummary {
    pub(super) fn fits(&self) -> bool {
        !self.runner_id.is_nil()
            && THREAD_PROGRAMS.contains(&self.program.as_str())
            && matches!(
                self.state.as_str(),
                "starting" | "working" | "needs_you" | "idle" | "stopped" | "unknown"
            )
            && self.title.chars().count() <= 80
            && !self.title.chars().any(char::is_control)
            && self.started_at <= self.activity_at
            && (1..=MAX_REVISION).contains(&self.revision)
            && self.repository.as_deref().is_none_or(is_repository)
    }
}
