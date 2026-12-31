//! The K1 output types of workstreams, and the record in their shape.

use std::collections::HashMap;

use async_graphql::{Enum, ID, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    fleet::agent_threads::Activity,
    work::{
        projects::MergeMethod,
        workstreams::{
            Level, facts,
            model::{self, Course},
            pieces::{self, Missing, Need, Note, State, Wait},
        },
    },
};

fn id(id: impl Into<Uuid>) -> ID {
    ID(id.into().to_string())
}

fn ids<T: Copy + Into<Uuid>>(ids: &[T]) -> Vec<ID> {
    ids.iter().copied().map(id).collect()
}

#[derive(SimpleObject)]
pub(super) struct Workstream {
    id: ID,
    revision: i32,
    /// 1 to 80 characters.
    name: String,
    state: Course,
    level: Level,
    brief: WorkstreamBrief,
    project_ids: Vec<ID>,
    /// Null: no lead (WKS-001).
    lead_bot_id: Option<ID>,
    merges: Vec<WorkstreamMerge>,
    /// Pieces that run at one time (WKS-009, WKS-042).
    at_once: i32,
    /// The review of a second agent before a merge (WKS-035).
    review: bool,
    /// The hub may merge a change of the files that define its checks (WKS-040).
    merges_own_checks: bool,
    /// Agents also get the text of accounts that are not in 'Who may ask' (WKS-043).
    reads_everyone: bool,
    /// In the order of the work. At most 500.
    pieces: Vec<WorkstreamPiece>,
    /// The open questions first, then the newest.
    decisions: Vec<WorkstreamDecision>,
    /// Text of the lead: what was finished, what waits for the person and what is next. At most 8,000 characters. Null before the first one.
    summary: Option<String>,
    summary_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    changed_at: DateTime<Utc>,
}

impl Workstream {
    /// `workstream` with the state of each piece, from its facts and what the threads do.
    pub(super) fn shown(workstream: model::Workstream, activity: &HashMap<Uuid, Activity>) -> Self {
        let definition = workstream.definition;
        let level = definition.level;
        let (summary, summary_at) = (workstream.summary)
            .map(|summary| (summary.text, summary.at))
            .unzip();
        Self {
            id: id(workstream.id),
            revision: workstream.revision,
            name: definition.name,
            state: workstream.course,
            level,
            brief: WorkstreamBrief {
                purpose: definition.brief.purpose,
                not_part_of_it: definition.brief.not_part_of_it,
                finished_when: definition.brief.finished_when,
                open_questions: definition.brief.open_questions,
            },
            project_ids: ids(&definition.projects),
            lead_bot_id: definition.lead.map(id),
            merges: definition.merges.into_iter().map(Into::into).collect(),
            at_once: definition.at_once,
            review: definition.review,
            merges_own_checks: definition.merges_own_checks,
            reads_everyone: definition.reads_everyone,
            pieces: (workstream.pieces.into_iter())
                .map(|piece| WorkstreamPiece::shown(piece, level, activity))
                .collect(),
            decisions: workstream.decisions.into_iter().map(Into::into).collect(),
            summary,
            summary_at,
            created_at: workstream.created_at,
            changed_at: workstream.changed_at,
        }
    }
}

/// Text of the person. It goes to the vendor of the agent program. A secret in it is VALIDATION (RED-001). Each part has at most 8,000 characters.
#[derive(SimpleObject)]
struct WorkstreamBrief {
    purpose: String,
    not_part_of_it: String,
    finished_when: String,
    open_questions: String,
}

/// One branch that the hub may merge into (WKS-034).
#[derive(SimpleObject)]
struct WorkstreamMerge {
    repository_id: ID,
    branch: String,
    method: MergeMethod,
    /// The project has a merge procedure of its own: the hub does not merge, and the piece is DONE when the branch has its commits (WKS-037).
    own_procedure: bool,
    /// The checks of the branch failed after a merge of this workstream. Only a repair goes in (WKS-038).
    broken: bool,
}

impl From<model::Merge> for WorkstreamMerge {
    fn from(merge: model::Merge) -> Self {
        Self {
            repository_id: id(merge.repository),
            branch: merge.branch,
            method: merge.method,
            own_procedure: merge.own_procedure,
            // The hub merges nothing yet (WK10), so no branch failed after a merge of it.
            broken: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum WorkstreamPieceState {
    Proposed,
    Accepted,
    Working,
    InReview,
    WaitsForYou,
    Done,
    Dropped,
}

/// Why a piece waits for the person. Fixed values, never the words of an agent.
#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum WorkstreamWait {
    Question,
    Access,
    Decision,
    OwnChecks,
    ReviewBlocks,
    NoResult,
    Merge,
    NothingChecked,
    RepositoryRule,
}

impl From<Wait> for WorkstreamWait {
    fn from(wait: Wait) -> Self {
        match wait {
            Wait::Question => Self::Question,
            Wait::Needs(Need::Access) => Self::Access,
            Wait::Needs(Need::Decision) => Self::Decision,
            Wait::Needs(Need::OwnChecks) => Self::OwnChecks,
            Wait::ReviewBlocks => Self::ReviewBlocks,
            Wait::NoResult => Self::NoResult,
            Wait::Merge => Self::Merge,
        }
    }
}

/// What does not agree in a piece.
#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum WorkstreamNote {
    /// An agent says that it is done, and the pull request is not merged (WKS-007).
    SaysDoneNotMerged,
    /// An agent says that it is done, and there is no result.
    SaysDoneNoResult,
    /// Its agent stopped with nothing to show (WKS-031).
    NothingToShow,
    /// The person changed a decision that it uses (WKS-024).
    DecisionChanged,
    /// The person changed the brief (WKS-032).
    BriefChanged,
}

impl From<Note> for WorkstreamNote {
    fn from(note: Note) -> Self {
        match note {
            Note::SaysDone(Missing::Merge) => Self::SaysDoneNotMerged,
            Note::SaysDone(Missing::Result) => Self::SaysDoneNoResult,
            Note::NothingToShow => Self::NothingToShow,
            Note::DecisionChanged => Self::DecisionChanged,
            Note::BriefChanged => Self::BriefChanged,
        }
    }
}

#[derive(SimpleObject)]
pub(super) struct WorkstreamPiece {
    id: ID,
    /// 1 to 120 characters.
    title: String,
    /// At most 8,000 characters.
    description: String,
    /// How we know that it is finished. At most 2,000 characters.
    finish_line: String,
    /// The hub sets it from facts, never from the words of an agent (WKS-006). A merge makes it `DONE` only when it went into a branch of merges, or into the default branch of a repository that has no entry there. A merge into a different branch finishes nothing.
    state: WorkstreamPieceState,
    /// Not null when state is `WAITS_FOR_YOU`, and only then.
    wait: Option<WorkstreamWait>,
    notes: Vec<WorkstreamNote>,
    /// The sentence of the lead that says which part of the brief it serves (WKS-033). Null for a piece of the person.
    serves: Option<String>,
    waits_for: Vec<ID>,
    repository_id: Option<ID>,
    /// At most 100.
    thread_ids: Vec<ID>,
    /// A pull request belongs to at most one piece.
    pull_request_number: Option<i32>,
    issue_number: Option<i32>,
    /// The merge commit on GitHub of the merge that finished the piece, by the hub or by a person. Null while no merge finished it, and when GitHub gave no commit.
    merged_sha: Option<String>,
    created_by_lead: bool,
    /// The lead proposes to drop this piece, with this reason of at most 2,000 characters. It drops nothing: each decision of the person on the piece takes it away.
    drop_proposed: Option<String>,
    changed_at: DateTime<Utc>,
}

impl WorkstreamPiece {
    pub(super) fn shown(
        piece: model::Piece,
        level: Level,
        activity: &HashMap<Uuid, Activity>,
    ) -> Self {
        let facts = facts::of(&piece, activity);
        let notes = facts::notes(&piece, &facts, level);
        let (state, wait) = match pieces::state(&facts, level) {
            State::Proposed => (WorkstreamPieceState::Proposed, None),
            State::Accepted => (WorkstreamPieceState::Accepted, None),
            State::Working => (WorkstreamPieceState::Working, None),
            State::InReview => (WorkstreamPieceState::InReview, None),
            State::WaitsForYou(wait) => (WorkstreamPieceState::WaitsForYou, Some(wait.into())),
            State::Done => (WorkstreamPieceState::Done, None),
            State::Dropped => (WorkstreamPieceState::Dropped, None),
        };
        Self {
            merged_sha: piece.finishing_commit().map(str::to_owned),
            id: id(piece.id),
            title: piece.outline.title,
            description: piece.outline.description,
            finish_line: piece.outline.finish_line,
            state,
            wait,
            notes: notes.into_iter().map(Into::into).collect(),
            serves: piece.serves,
            waits_for: ids(&piece.outline.waits_for),
            repository_id: piece.outline.repository.map(id),
            thread_ids: ids(&piece.threads),
            pull_request_number: piece.pull_request.map(|linked| linked.number),
            issue_number: piece.issue,
            created_by_lead: piece.by_lead,
            drop_proposed: piece.drop_proposed,
            changed_at: piece.changed_at,
        }
    }
}

#[derive(SimpleObject)]
pub(super) struct WorkstreamDecision {
    id: ID,
    revision: i32,
    question: String,
    /// 2 to 4 answers.
    options: Vec<String>,
    recommendation: Option<String>,
    /// Null while it is open.
    answer: Option<String>,
    reason: Option<String>,
    /// True: the lead decided it in `FULL_AUTO` (WKS-039).
    by_lead: bool,
    piece_ids: Vec<ID>,
    asked_at: DateTime<Utc>,
    decided_at: Option<DateTime<Utc>>,
}

impl From<model::Decision> for WorkstreamDecision {
    fn from(decision: model::Decision) -> Self {
        Self {
            id: id(decision.id),
            revision: decision.revision,
            question: decision.question,
            options: decision.options,
            recommendation: decision.recommendation,
            answer: decision.answer,
            reason: decision.reason,
            by_lead: decision.by_lead,
            piece_ids: ids(&decision.pieces),
            asked_at: decision.asked_at,
            decided_at: decision.decided_at,
        }
    }
}
