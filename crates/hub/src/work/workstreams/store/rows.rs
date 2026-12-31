//! The rows of the schema `workstreams`, and how they become the record.

use chrono::{DateTime, Utc};

use crate::{
    ids::{BotId, ProjectId, RepositoryId, WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::{
        projects::MergeMethod,
        workstreams::{
            Error, Level,
            model::{
                Brief, Course, Decision, Definition, Linked, Merge, Merged, Outline, Piece, Seen,
                Standing, Summary, Workstream,
            },
        },
    },
};

#[derive(sqlx::FromRow)]
pub(super) struct Head {
    pub(super) id: WorkstreamId,
    revision: i32,
    name: String,
    state: String,
    level: String,
    purpose: String,
    not_part_of_it: String,
    finished_when: String,
    open_questions: String,
    lead_bot_id: Option<BotId>,
    at_once: i32,
    review: bool,
    merges_own_checks: bool,
    reads_everyone: bool,
    summary: Option<String>,
    summary_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    changed_at: DateTime<Utc>,
}

/// What the other tables hold of one workstream, each in its order.
#[derive(Default)]
pub(super) struct Parts {
    pub(super) projects: Vec<ProjectId>,
    pub(super) merges: Vec<Merge>,
    pub(super) pieces: Vec<Piece>,
    pub(super) decisions: Vec<Decision>,
}

impl Head {
    pub(super) fn with(self, parts: Parts) -> Result<Workstream, Error> {
        Ok(Workstream {
            id: self.id,
            revision: self.revision,
            course: Course::parse(&self.state).ok_or(Error::Unreadable)?,
            definition: Definition {
                name: self.name,
                level: Level::parse(&self.level).ok_or(Error::Unreadable)?,
                brief: Brief {
                    purpose: self.purpose,
                    not_part_of_it: self.not_part_of_it,
                    finished_when: self.finished_when,
                    open_questions: self.open_questions,
                },
                projects: parts.projects,
                lead: self.lead_bot_id,
                merges: parts.merges,
                at_once: self.at_once,
                review: self.review,
                merges_own_checks: self.merges_own_checks,
                reads_everyone: self.reads_everyone,
            },
            pieces: parts.pieces,
            decisions: parts.decisions,
            summary: (self.summary.zip(self.summary_at)).map(|(text, at)| Summary { text, at }),
            created_at: self.created_at,
            changed_at: self.changed_at,
        })
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct MergeRow {
    pub(super) workstream_id: WorkstreamId,
    repository_id: RepositoryId,
    branch: String,
    method: String,
    own_procedure: bool,
}

impl MergeRow {
    pub(super) fn into_merge(self) -> Result<Merge, Error> {
        let method = match self.method.as_str() {
            "merge" => MergeMethod::Merge,
            "squash" => MergeMethod::Squash,
            "rebase" => MergeMethod::Rebase,
            _ => return Err(Error::Unreadable),
        };
        Ok(Merge {
            repository: self.repository_id,
            branch: self.branch,
            method,
            own_procedure: self.own_procedure,
        })
    }
}

#[derive(sqlx::FromRow)]
struct PullRequestRow {
    pull_request_number: Option<i32>,
    pull_request_state: Option<String>,
    pull_request_revision: i32,
    pull_request_seen_at: Option<DateTime<Utc>>,
    merged_base: Option<String>,
    merged_into_default: bool,
    merged_sha: Option<String>,
    merge_finishes: bool,
}

impl PullRequestRow {
    fn into_linked(self) -> Result<Option<Linked>, Error> {
        let merged = self.merged_base.map(|base| Merged {
            base,
            into_default: self.merged_into_default,
            commit: self.merged_sha,
        });
        let seen = match self.pull_request_state {
            Some(word) => Some(Seen::from_parts(&word, merged).ok_or(Error::Unreadable)?),
            None => None,
        };
        Ok(self.pull_request_number.map(|number| Linked {
            number,
            seen,
            finishes: self.merge_finishes,
            revision: self.pull_request_revision,
            seen_at: self.pull_request_seen_at,
        }))
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct PieceRow {
    id: WorkstreamPieceId,
    pub(super) workstream_id: WorkstreamId,
    title: String,
    description: String,
    finish_line: String,
    serves: Option<String>,
    by_lead: bool,
    standing: String,
    repository_id: Option<RepositoryId>,
    issue_number: Option<i32>,
    #[sqlx(flatten)]
    pull_request: PullRequestRow,
    decision_changed: bool,
    brief_changed: bool,
    drop_proposed: Option<String>,
    changed_at: DateTime<Utc>,
    waits_for: Vec<WorkstreamPieceId>,
    threads: Vec<uuid::Uuid>,
}

impl PieceRow {
    pub(super) fn into_piece(self) -> Result<Piece, Error> {
        Ok(Piece {
            id: self.id,
            outline: Outline {
                title: self.title,
                description: self.description,
                finish_line: self.finish_line,
                repository: self.repository_id,
                waits_for: self.waits_for,
            },
            standing: Standing::parse(&self.standing).ok_or(Error::Unreadable)?,
            serves: self.serves,
            by_lead: self.by_lead,
            threads: self.threads,
            issue: self.issue_number,
            pull_request: self.pull_request.into_linked()?,
            decision_changed: self.decision_changed,
            brief_changed: self.brief_changed,
            drop_proposed: self.drop_proposed,
            changed_at: self.changed_at,
        })
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct DecisionRow {
    id: WorkstreamDecisionId,
    pub(super) workstream_id: WorkstreamId,
    revision: i32,
    question: String,
    options: Vec<String>,
    recommendation: Option<String>,
    answer: Option<String>,
    reason: Option<String>,
    by_lead: bool,
    pieces: Vec<WorkstreamPieceId>,
    asked_at: DateTime<Utc>,
    decided_at: Option<DateTime<Utc>>,
}

impl From<DecisionRow> for Decision {
    fn from(row: DecisionRow) -> Self {
        Self {
            id: row.id,
            revision: row.revision,
            question: row.question,
            options: row.options,
            recommendation: row.recommendation,
            answer: row.answer,
            reason: row.reason,
            by_lead: row.by_lead,
            pieces: row.pieces,
            asked_at: row.asked_at,
            decided_at: row.decided_at,
        }
    }
}
