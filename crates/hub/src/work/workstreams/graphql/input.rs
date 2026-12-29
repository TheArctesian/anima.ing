//! The K1 inputs of workstreams, as the drafts that `definition` checks.

use async_graphql::{Enum, ID, InputObject};

use crate::work::{
    projects::MergeMethod,
    workstreams::{
        Level,
        definition::{Draft, DraftMerge, DraftPiece},
        model::{Brief, Standing},
    },
};

#[derive(InputObject)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one switch of the K1 input"
)]
pub(super) struct WorkstreamInput {
    name: String,
    #[graphql(default_with = "Level::FullAuto")]
    level: Level,
    brief: WorkstreamBriefInput,
    /// 1 to 20 projects.
    project_ids: Vec<ID>,
    lead_bot_id: Option<ID>,
    /// At most 50.
    #[graphql(default)]
    merges: Vec<WorkstreamMergeInput>,
    /// 1 or more. Null: 4 in `FULL_AUTO`, else 2. No upper limit (R-766).
    at_once: Option<i32>,
    #[graphql(default = true)]
    review: bool,
    #[graphql(default)]
    merges_own_checks: bool,
    #[graphql(default)]
    reads_everyone: bool,
    /// The person saw the projects, the branches and what a merge starts there (WKS-020).
    #[graphql(default)]
    confirmed: bool,
}

#[derive(InputObject)]
struct WorkstreamBriefInput {
    purpose: String,
    #[graphql(default)]
    not_part_of_it: String,
    #[graphql(default)]
    finished_when: String,
    #[graphql(default)]
    open_questions: String,
}

#[derive(InputObject)]
struct WorkstreamMergeInput {
    repository_id: ID,
    branch: String,
    method: MergeMethod,
    #[graphql(default)]
    own_procedure: bool,
}

impl From<WorkstreamInput> for Draft {
    fn from(input: WorkstreamInput) -> Self {
        Self {
            name: input.name,
            level: input.level,
            brief: Brief {
                purpose: input.brief.purpose,
                not_part_of_it: input.brief.not_part_of_it,
                finished_when: input.brief.finished_when,
                open_questions: input.brief.open_questions,
            },
            projects: input.project_ids.into_iter().map(|id| id.0).collect(),
            lead: input.lead_bot_id.map(|id| id.0),
            merges: (input.merges.into_iter())
                .map(|merge| DraftMerge {
                    repository: merge.repository_id.0,
                    branch: merge.branch,
                    method: merge.method,
                    own_procedure: merge.own_procedure,
                })
                .collect(),
            at_once: input.at_once,
            review: input.review,
            merges_own_checks: input.merges_own_checks,
            reads_everyone: input.reads_everyone,
            confirmed: input.confirmed,
        }
    }
}

#[derive(InputObject)]
pub(super) struct WorkstreamPieceInput {
    title: String,
    #[graphql(default)]
    description: String,
    #[graphql(default)]
    finish_line: String,
    repository_id: Option<ID>,
    /// At most 50 pieces of the same workstream.
    #[graphql(default)]
    waits_for: Vec<ID>,
}

impl From<WorkstreamPieceInput> for DraftPiece {
    fn from(input: WorkstreamPieceInput) -> Self {
        Self {
            title: input.title,
            description: input.description,
            finish_line: input.finish_line,
            repository: input.repository_id.map(|id| id.0),
            waits_for: input.waits_for.into_iter().map(|id| id.0).collect(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum WorkstreamPieceDecision {
    Accept,
    Drop,
    Done,
}

impl From<WorkstreamPieceDecision> for Standing {
    fn from(decision: WorkstreamPieceDecision) -> Self {
        match decision {
            WorkstreamPieceDecision::Accept => Self::Accepted,
            WorkstreamPieceDecision::Drop => Self::Dropped,
            WorkstreamPieceDecision::Done => Self::Done,
        }
    }
}

/// Exactly one field, or VALIDATION. The pull request and the issue are of the repository of the piece.
#[derive(InputObject)]
pub(super) struct WorkstreamLinkInput {
    pub(super) thread_id: Option<ID>,
    pub(super) pull_request_number: Option<i32>,
    pub(super) issue_number: Option<i32>,
}
