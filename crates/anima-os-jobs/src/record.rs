use crate::{Name, Subject};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

pub(crate) const SCHEMA: u8 = 1;
pub(crate) const FILE_LIMIT: u64 = 16 * 1024;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Queued,
    Running,
    /// Needs a person before it can go on.
    Waiting,
    Succeeded,
    Failed,
    Cancelled,
    /// The worker stopped before the end, for example because the power failed.
    Interrupted,
}

impl fmt::Display for State {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Interrupted => "interrupted",
        })
    }
}

/// What the owner may do with interrupted work.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AfterRestart {
    /// Go on from the checkpoint of the owner.
    Resume,
    /// Look at the real state of the machine first.
    Check,
    /// Ask a person. Only a new request can do the work again.
    None,
}

/// New work, before it is in the journal.
#[derive(Clone, Debug)]
pub struct Draft {
    /// The id of the request. A repeated request gives the same job.
    pub id: Uuid,
    pub kind: Name,
    pub subject: Subject,
    pub after_restart: AfterRestart,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    pub schema: u8,
    pub id: Uuid,
    pub owner: Name,
    pub kind: Name,
    pub subject: Subject,
    pub state: State,
    pub step: Option<Name>,
    pub error: Option<Name>,
    pub after_restart: AfterRestart,
    pub can_cancel: bool,
    pub cancel_requested: bool,
    pub created_at: u64,
    pub updated_at: u64,
    /// When a person dismissed the job, or later work made its failure out of date.
    pub cleared_at: Option<u64>,
    pub revision: u64,
}

impl Record {
    pub(crate) fn queued(draft: Draft, owner: Name, now: u64) -> Self {
        Self {
            schema: SCHEMA,
            id: draft.id,
            owner,
            kind: draft.kind,
            subject: draft.subject,
            state: State::Queued,
            step: None,
            error: None,
            after_restart: draft.after_restart,
            can_cancel: true,
            cancel_requested: false,
            created_at: now,
            updated_at: now,
            cleared_at: None,
            revision: 0,
        }
    }

    /// The job belongs in the list of current work. Other jobs belong in the activity only.
    #[must_use]
    pub fn active(&self) -> bool {
        self.cleared_at.is_none() && !matches!(self.state, State::Succeeded | State::Cancelled)
    }

    pub(crate) fn same_work(&self, other: &Self) -> bool {
        self.kind == other.kind && self.subject == other.subject
    }

    pub(crate) fn valid(&self) -> bool {
        self.schema == SCHEMA
            && !self.id.is_nil()
            && self.revision > 0
            && (self.state == State::Failed) == self.error.is_some()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    Bytes,
    Files,
    /// Whole folders, applications or drives, for a job that works through several.
    Things,
    Percent,
}

/// How far the present step is. With no known total, the console shows the step only.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Progress {
    pub done: u64,
    pub total: Option<u64>,
    pub unit: Unit,
}

/// The progress as it is saved. The step makes the progress of an earlier step useless.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SavedProgress {
    pub schema: u8,
    pub step: Option<Name>,
    pub progress: Progress,
}

impl SavedProgress {
    /// The progress, when it belongs to the present step of `record` and makes sense.
    pub(crate) fn of(self, record: &Record) -> Option<Progress> {
        let sensible = self
            .progress
            .total
            .is_none_or(|total| self.progress.done <= total);
        (self.schema == SCHEMA && self.step == record.step && sensible).then_some(self.progress)
    }
}
