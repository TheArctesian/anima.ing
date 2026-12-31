//! What each call of a run does on its locked workstream, in the transaction of the caller (WKS-014,
//! WKS-015). It gives the words for the lead and the entry of the change, which the caller writes.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    calls::{Call, Proposal, Question},
    moved, reading, refusal,
    room::REPOSITORIES_MAX,
    starting::NotNow,
};
use crate::{
    api_errors::FieldError,
    fleet::events::TrailEntry,
    ids::{WorkstreamDecisionId, WorkstreamPieceId},
    work::{
        projects,
        workstreams::{
            Error, FOREIGN_REPOSITORY,
            changes::new_piece,
            facts,
            model::{Summary, Workstream},
            store::{self, Author, Thing},
            trail,
        },
    },
};

pub(super) const KEY_TAKEN: &str =
    "You used that key for a different kind of thing. Use a new key for each new thing.";

/// The words of the answer to a call, and the entry of its change, if it changed something.
pub(super) struct Done {
    pub(super) content: String,
    pub(super) refused: bool,
    pub(super) entry: Option<TrailEntry>,
}

impl Done {
    pub(super) fn said(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            refused: false,
            entry: None,
        }
    }

    pub(super) fn changed(content: impl Into<String>, entry: TrailEntry) -> Self {
        Self {
            entry: Some(entry),
            ..Self::said(content)
        }
    }

    pub(super) fn refused(content: impl Into<String>) -> Self {
        Self {
            refused: true,
            ..Self::said(content)
        }
    }

    /// The names of the fields with the fixed words of each refusal.
    pub(super) fn invalid(fields: &[FieldError]) -> Self {
        let words = fields.iter().map(ToString::to_string);
        Self::refused(words.collect::<Vec<_>>().join("\n"))
    }
}

/// Does `call` of the run `run` on the locked `workstream`. A key that the run used gives the thing
/// that it made, also when the workstream would refuse a new one now.
pub(super) async fn apply(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    call: &Call,
    now: DateTime<Utc>,
) -> Result<Done, Error> {
    let key = match call {
        Call::Propose(proposal) => Some(&proposal.key),
        Call::Ask(question) => Some(&question.key),
        Call::Read
        | Call::Move { .. }
        | Call::ProposeDrop { .. }
        | Call::Summarise { .. }
        | Call::Start(_) => None,
    };
    if let Some(key) = key
        && let Some(made) = store::thing_of_call(&mut *conn, (run, key)).await?
    {
        return Ok(repeated(call, made));
    }
    if let Some(refused) = refusal(workstream, call) {
        return Ok(Done::refused(refused.to_string()));
    }
    let leading = (run, workstream);
    match call {
        Call::Read => read(conn, workstream).await,
        Call::Propose(proposal) => propose(conn, leading, proposal, now).await,
        Call::Ask(question) => ask(conn, leading, question, now).await,
        Call::Move { piece, after } => put(conn, leading, (*piece, *after)).await,
        Call::ProposeDrop { piece, reason } => {
            propose_drop(conn, leading, (*piece, reason), now).await
        }
        Call::Summarise { text } => summarise(conn, leading, text, now).await,
        // `runs` gives a start to `starting`, because its computer sees it only after the commit.
        Call::Start(_) => Ok(Done::refused(NotNow::Busy.to_string())),
    }
}

fn repeated(call: &Call, made: Thing) -> Done {
    match (call, made) {
        (Call::Propose(_), Thing::Piece(piece)) => Done::said(proposed(piece)),
        (Call::Ask(_), Thing::Question(question)) => Done::said(asked(question)),
        _ => Done::refused(KEY_TAKEN),
    }
}

fn proposed(piece: WorkstreamPieceId) -> String {
    format!("The piece {piece} is in the workstream. The person accepts or drops it.")
}

fn asked(question: WorkstreamDecisionId) -> String {
    format!(
        "The question {question} is in the workstream. Read the workstream later for the answer."
    )
}

async fn read(conn: &mut PgConnection, workstream: &Workstream) -> Result<Done, Error> {
    let activity = facts::activity(&mut *conn, std::slice::from_ref(workstream)).await?;
    let definition = &workstream.definition;
    let merged: Vec<_> = (definition.merges.iter())
        .map(|merge| merge.repository)
        .collect();
    let most = u32::try_from(REPOSITORIES_MAX + 1).unwrap_or(u32::MAX);
    let repositories = projects::repositories_of(conn, &definition.projects, &merged, most).await?;
    Ok(Done::said(reading::text(
        workstream,
        &activity,
        &repositories,
    )?))
}

async fn propose(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    proposal: &Proposal,
    now: DateTime<Utc>,
) -> Result<Done, Error> {
    let outline = &proposal.outline;
    let project = match outline.repository {
        Some(repository) => projects::project_of_repository(&mut *conn, repository).await?,
        None => None,
    };
    let author = Author::Lead {
        serves: &proposal.serves,
    };
    let piece = match new_piece(conn, workstream, (outline, project, author), now).await {
        Ok((_, piece)) => piece,
        Err(Error::Invalid(fields)) => return Ok(Done::invalid(&fields)),
        // As a repository of a different project: the lead does not learn which IDs exist.
        Err(Error::NoRepository) => {
            let foreign = FieldError::new("repositoryId", FOREIGN_REPOSITORY);
            return Ok(Done::invalid(&[foreign]));
        }
        Err(error) => return Err(error),
    };
    store::keep_call(conn, (run, &proposal.key), Thing::Piece(piece.id)).await?;
    let entry = trail::piece_proposed(run, workstream.id, &piece);
    Ok(Done::changed(proposed(piece.id), entry))
}

async fn ask(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    question: &Question,
    now: DateTime<Utc>,
) -> Result<Done, Error> {
    let id = WorkstreamDecisionId::from(Uuid::now_v7());
    store::ask(conn, (workstream.id, id), question, now).await?;
    store::keep_call(conn, (run, &question.key), Thing::Question(id)).await?;
    let entry = trail::question_asked(run, workstream.id, (id, &question.pieces));
    Ok(Done::changed(asked(id), entry))
}

async fn put(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    (piece, after): (WorkstreamPieceId, Option<WorkstreamPieceId>),
) -> Result<Done, Error> {
    const THERE: &str = "The piece is in that place.";
    let order: Vec<_> = workstream.pieces.iter().map(|piece| piece.id).collect();
    let wanted = moved(&order, piece, after);
    if wanted == order {
        return Ok(Done::said(THERE));
    }
    store::place(&mut *conn, workstream.id, &wanted).await?;
    let ordered = store::get(conn, workstream.id).await?;
    let ordered = ordered.ok_or(Error::NotFound)?;
    Ok(Done::changed(THERE, trail::piece_moved(run, &ordered)))
}

async fn propose_drop(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    (piece, reason): (WorkstreamPieceId, &str),
    now: DateTime<Utc>,
) -> Result<Done, Error> {
    const ASKED: &str = "The person sees your proposal to drop the piece. It stays until then.";
    let marked = (workstream.piece(piece)).and_then(|piece| piece.drop_proposed.as_deref());
    if marked == Some(reason) {
        return Ok(Done::said(ASKED));
    }
    store::propose_drop(conn, piece, reason, now).await?;
    let entry = trail::drop_proposed(run, workstream.id, piece);
    Ok(Done::changed(ASKED, entry))
}

async fn summarise(
    conn: &mut PgConnection,
    (run, workstream): (Uuid, &Workstream),
    text: &str,
    now: DateTime<Utc>,
) -> Result<Done, Error> {
    const WRITTEN: &str = "The workstream has your summary.";
    let same = |summary: &Summary| summary.text == text;
    if workstream.summary.as_ref().is_some_and(same) {
        return Ok(Done::said(WRITTEN));
    }
    store::summarise(conn, workstream.id, text, now).await?;
    let entry = trail::summarised(run, workstream.id);
    Ok(Done::changed(WRITTEN, entry))
}
