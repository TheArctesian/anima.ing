//! The record of a workstream (WKS-001 to WKS-010, WKS-022 to WKS-024).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{Level, pieces};
use crate::{
    ids::{BotId, ProjectId, RepositoryId, WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::projects::MergeMethod,
};

/// Whether the workstream goes on (WKS-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "WorkstreamState")]
pub enum Course {
    Active,
    Paused,
    Finished,
}

impl Course {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Finished => "finished",
        }
    }

    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "active" => Some(Self::Active),
            "paused" => Some(Self::Paused),
            "finished" => Some(Self::Finished),
            _ => None,
        }
    }
}

/// The four parts of the brief (WKS-002). Text of the person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brief {
    pub purpose: String,
    pub not_part_of_it: String,
    pub finished_when: String,
    pub open_questions: String,
}

/// One branch that the hub may merge into (WKS-034).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merge {
    pub repository: RepositoryId,
    pub branch: String,
    pub method: MergeMethod,
    /// The project has a merge procedure of its own (WKS-037).
    pub own_procedure: bool,
}

/// What the person sets at makeWorkstream and changeWorkstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub name: String,
    pub level: Level,
    pub brief: Brief,
    pub projects: Vec<ProjectId>,
    pub lead: Option<BotId>,
    pub merges: Vec<Merge>,
    /// Pieces that run at one time (WKS-009, WKS-042).
    pub at_once: i32,
    /// The review of a second agent before a merge (WKS-035).
    pub review: bool,
    /// The hub may merge a change of the files that define its checks (WKS-040).
    pub merges_own_checks: bool,
    /// Agents also get the text of accounts that are not in "Who may ask" (WKS-043).
    pub reads_everyone: bool,
}

#[derive(Clone, Debug)]
pub struct Workstream {
    pub id: WorkstreamId,
    pub revision: i32,
    pub course: Course,
    pub definition: Definition,
    /// In the order of the work (WKS-008).
    pub pieces: Vec<Piece>,
    /// The open questions first, then the newest.
    pub decisions: Vec<Decision>,
    pub summary: Option<Summary>,
    pub created_at: DateTime<Utc>,
    pub changed_at: DateTime<Utc>,
}

/// What the lead says of the work: what was finished, what waits and what is next (WKS-014).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub text: String,
    pub at: DateTime<Utc>,
}

impl Workstream {
    #[must_use]
    pub fn piece(&self, id: WorkstreamPieceId) -> Option<&Piece> {
        self.pieces.iter().find(|piece| piece.id == id)
    }
}

/// The word of the person on a piece. It is one fact of its state, and not the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Proposed,
    Accepted,
    Dropped,
    Done,
}

impl Standing {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Accepted => "accepted",
            Self::Dropped => "dropped",
            Self::Done => "done",
        }
    }

    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "proposed" => Some(Self::Proposed),
            "accepted" => Some(Self::Accepted),
            "dropped" => Some(Self::Dropped),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

/// What the person writes of a piece (WKS-005).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    pub title: String,
    pub description: String,
    /// How we know that it is finished.
    pub finish_line: String,
    pub repository: Option<RepositoryId>,
    /// Pieces of the same workstream that end before this one starts (WKS-008).
    pub waits_for: Vec<WorkstreamPieceId>,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub id: WorkstreamPieceId,
    pub outline: Outline,
    pub standing: Standing,
    /// The lead says which part of the brief it serves (WKS-033); `None` for one of the person.
    pub serves: Option<String>,
    pub by_lead: bool,
    /// Threads that the person linked, in the order of the links.
    pub threads: Vec<Uuid>,
    pub issue: Option<i32>,
    pub pull_request: Option<Linked>,
    /// The person changed a decision that it uses (WKS-024).
    pub decision_changed: bool,
    /// The person changed the brief after the start of the piece (WKS-032).
    pub brief_changed: bool,
    /// The lead proposes to drop it, with this reason. Each decision of the person takes it away.
    pub drop_proposed: Option<String>,
    pub changed_at: DateTime<Utc>,
}

/// A linked pull request, and the last fact of it that the hub stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    pub number: i32,
    pub seen: Option<Seen>,
    /// The merge went into a branch that finishes the piece (WKS-006, WKS-034).
    pub finishes: bool,
    /// Goes up with each link and each read, so an older answer of GitHub is not stored.
    pub revision: i32,
    pub seen_at: Option<DateTime<Utc>>,
}

impl Linked {
    pub(super) fn fact(&self) -> Option<pieces::PullRequest> {
        self.seen.as_ref().map(|seen| match seen {
            Seen::Open { ready } => pieces::PullRequest::Open { ready: *ready },
            Seen::Failed => pieces::PullRequest::Open { ready: false },
            Seen::Closed => pieces::PullRequest::Closed,
            Seen::Merged(_) if self.finishes => pieces::PullRequest::Merged,
            Seen::Merged(_) => pieces::PullRequest::MergedElsewhere,
        })
    }

    #[must_use]
    pub const fn merged(&self) -> Option<&Merged> {
        match &self.seen {
            Some(Seen::Merged(merged)) => Some(merged),
            _ => None,
        }
    }
}

/// A merge that GitHub shows, by the hub or by a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    /// The branch that it went into.
    pub base: String,
    /// That branch was the default branch of the repository, as the hub knew it then.
    pub into_default: bool,
    /// The merge commit: 40 lower-case hex digits; `None` when GitHub gave none.
    pub commit: Option<String>,
}

/// What the hub saw of a pull request on GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    Open {
        /// GitHub says CLEAN: no conflict, and the checks passed.
        ready: bool,
    },
    /// Open: its checks ended, and one of them failed.
    Failed,
    Closed,
    Merged(Merged),
}

impl Seen {
    /// The stored word.
    pub(super) const fn as_str(&self) -> &'static str {
        match self {
            Self::Open { ready: false } => "open",
            Self::Open { ready: true } => "ready",
            Self::Failed => "failed",
            Self::Closed => "closed",
            Self::Merged(_) => "merged",
        }
    }

    pub(super) fn from_parts(word: &str, merged: Option<Merged>) -> Option<Self> {
        match (word, merged) {
            ("open", None) => Some(Self::Open { ready: false }),
            ("ready", None) => Some(Self::Open { ready: true }),
            ("failed", None) => Some(Self::Failed),
            ("closed", None) => Some(Self::Closed),
            ("merged", Some(merged)) => Some(Self::Merged(merged)),
            _ => None,
        }
    }
}

impl Piece {
    /// The merge commit, when the merge finished the piece and GitHub gave one.
    #[must_use]
    pub fn finishing_commit(&self) -> Option<&str> {
        let linked = self.pull_request.as_ref()?;
        linked
            .merged()?
            .commit
            .as_deref()
            .filter(|_| linked.finishes)
    }
}

/// A thing that the person links to a piece (WKS-004), which the caller saw exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Thread(Uuid),
    Issue(i32),
    PullRequest(Found),
}

/// A pull request that GitHub has, as the hub read it for a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub number: i32,
    pub seen: Seen,
    /// [`Linked::revision`] of the piece before the read; 0 for a piece with no pull request.
    pub before: i32,
}

/// One good read of the linked pull request of a piece.
#[derive(Clone, Debug)]
pub struct Reading {
    pub piece: WorkstreamPieceId,
    /// [`Linked::revision`] before the read.
    pub before: i32,
    /// The new fact; `None` when nothing changed or GitHub has no such pull request now.
    pub seen: Option<Seen>,
}

/// A question to the person, and its decision once it has an answer (WKS-022, WKS-023).
#[derive(Clone, Debug)]
pub struct Decision {
    pub id: WorkstreamDecisionId,
    pub revision: i32,
    pub question: String,
    pub options: Vec<String>,
    pub recommendation: Option<String>,
    pub answer: Option<String>,
    pub reason: Option<String>,
    pub by_lead: bool,
    /// The pieces that wait for the answer, or that used it.
    pub pieces: Vec<WorkstreamPieceId>,
    pub asked_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
}
