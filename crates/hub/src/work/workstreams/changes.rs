//! What the person changes (WKS-001 to WKS-010, WKS-022 to WKS-024, WKS-032). Each change runs in
//! the transaction of its caller, which writes the audit entry in it, and locks its workstream
//! first.

mod stopping;

pub use self::stopping::{Stopped, stop};

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    Error, FOREIGN_REPOSITORY, definition,
    model::{Course, Decision, Definition, Outline, Piece, Standing, Workstream},
    store::{self, Author},
};
use crate::{
    fleet::agent_threads::{self, Activity},
    ids::{ProjectId, WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
};

/// The most pieces in one workstream, the dropped and the finished ones included.
const PIECES_MAX: usize = 500;

/// The workstream, locked for the transaction, when `revision` is its current one.
async fn at_revision(
    conn: &mut PgConnection,
    id: WorkstreamId,
    revision: i32,
) -> Result<Workstream, Error> {
    let workstream = store::lock(conn, id).await?.ok_or(Error::NotFound)?;
    if workstream.revision == revision {
        Ok(workstream)
    } else {
        Err(Error::Stale)
    }
}

async fn reread(conn: &mut PgConnection, id: WorkstreamId) -> Result<Workstream, Error> {
    store::get(conn, id).await?.ok_or(Error::NotFound)
}

/// Locks the workstream of the piece, and gives both.
pub(super) async fn locked_piece(
    conn: &mut PgConnection,
    id: WorkstreamPieceId,
) -> Result<(Workstream, Piece), Error> {
    let of = store::workstream_of_piece(&mut *conn, id).await?;
    let workstream = store::lock(conn, of.ok_or(Error::NoPiece)?).await?;
    let workstream = workstream.ok_or(Error::NoPiece)?;
    let piece = workstream.piece(id).ok_or(Error::NoPiece)?.clone();
    Ok((workstream, piece))
}

pub(super) async fn reread_piece(
    conn: &mut PgConnection,
    (of, id): (WorkstreamId, WorkstreamPieceId),
) -> Result<(Workstream, Piece), Error> {
    let workstream = reread(conn, of).await?;
    let piece = workstream.piece(id).ok_or(Error::NoPiece)?.clone();
    Ok((workstream, piece))
}

/// Makes a workstream whose references [`super::verify`] checked.
///
/// # Errors
/// `Database`.
pub async fn make(
    conn: &mut PgConnection,
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<Workstream, Error> {
    let id = WorkstreamId::from(Uuid::now_v7());
    store::write_definition(conn, (id, true), definition, now).await?;
    reread(conn, id).await
}

/// Replaces the definition, and gives the workstream before and after. A changed brief marks
/// each piece that started and is not finished (WKS-032).
///
/// # Errors
/// `NotFound`, or `Stale` for an old revision.
pub async fn change(
    conn: &mut PgConnection,
    (id, revision): (WorkstreamId, i32),
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<(Workstream, Workstream), Error> {
    let before = at_revision(conn, id, revision).await?;
    store::write_definition(conn, (id, false), definition, now).await?;
    if before.definition.brief != definition.brief {
        store::brief_changed(&mut *conn, id).await?;
    }
    // A new branch in `merges` can finish a piece that was merged into it before.
    store::finish_merged(&mut *conn, id).await?;
    let after = reread(conn, id).await?;
    Ok((before, after))
}

/// # Errors
/// `NotFound`, or `Stale` for an old revision.
pub async fn set_state(
    conn: &mut PgConnection,
    (id, revision): (WorkstreamId, i32),
    course: Course,
    now: DateTime<Utc>,
) -> Result<Workstream, Error> {
    at_revision(conn, id, revision).await?;
    store::set_course(&mut *conn, id, course, now).await?;
    reread(conn, id).await
}

/// Deletes the record and gives what it was. The threads, the branches and the pull requests stay.
///
/// # Errors
/// `NotFound`; `Invalid` when `confirm` is not the name; `ThreadWorks` while a linked thread has a
/// turn or a question.
pub async fn delete(
    conn: &mut PgConnection,
    id: WorkstreamId,
    confirm: &str,
) -> Result<Workstream, Error> {
    let workstream = store::lock(conn, id).await?.ok_or(Error::NotFound)?;
    if workstream.definition.name != confirm {
        return Err(Error::invalid("confirm", "Not the name of the workstream."));
    }
    let threads: Vec<Uuid> = (workstream.pieces.iter())
        .flat_map(|piece| piece.threads.iter().copied())
        .collect();
    let activity = agent_threads::activity(&mut *conn, &threads).await?;
    if activity.values().any(|now| *now != Activity::Rests) {
        return Err(Error::ThreadWorks);
    }
    store::delete(conn, id).await?;
    Ok(workstream)
}

/// A piece that [`add_piece`] gives: made now, or by the same request before.
pub struct Added {
    pub workstream: Workstream,
    pub piece: Piece,
    pub made: bool,
}

/// Adds a piece, which is accepted because the person wrote it (WKS-005). `project` is the project
/// of the repository of the outline.
///
/// # Errors
/// `NotFound`; `NoRepository`; `RequestTaken`; `Invalid` for a repository or a piece of a
/// different workstream, or for more than 500 pieces.
pub async fn add_piece(
    conn: &mut PgConnection,
    (of, request): (WorkstreamId, Uuid),
    (outline, project): (&Outline, Option<ProjectId>),
    now: DateTime<Utc>,
) -> Result<Added, Error> {
    let workstream = store::lock(conn, of).await?.ok_or(Error::NotFound)?;
    if let Some((holder, id)) = store::piece_of_request(&mut *conn, request).await? {
        if holder != of {
            return Err(Error::RequestTaken);
        }
        let piece = workstream.piece(id).ok_or(Error::NoPiece)?.clone();
        return Ok(Added {
            workstream,
            piece,
            made: false,
        });
    }
    let author = Author::Person { request };
    let (workstream, piece) = new_piece(conn, &workstream, (outline, project, author), now).await?;
    Ok(Added {
        workstream,
        piece,
        made: true,
    })
}

/// Adds a piece of `author` to the locked `workstream`, when it has room and the outline names only
/// what is of it. `project` is as for [`add_piece`].
pub(super) async fn new_piece(
    conn: &mut PgConnection,
    workstream: &Workstream,
    (outline, project, author): (&Outline, Option<ProjectId>, Author<'_>),
    now: DateTime<Utc>,
) -> Result<(Workstream, Piece), Error> {
    if workstream.pieces.len() >= PIECES_MAX {
        let full = "The workstream has 500 pieces. Make another workstream.";
        return Err(Error::invalid("workstream", full));
    }
    if outline.repository.is_some() {
        let project = project.ok_or(Error::NoRepository)?;
        if !workstream.definition.projects.contains(&project) {
            return Err(Error::invalid("repositoryId", FOREIGN_REPOSITORY));
        }
    }
    let known = (outline.waits_for.iter()).all(|id| workstream.piece(*id).is_some());
    if !known {
        let foreign = "Name only pieces of the same workstream.";
        return Err(Error::invalid("waitsFor", foreign));
    }
    let id = WorkstreamPieceId::from(Uuid::now_v7());
    store::add_piece(conn, (workstream.id, id, author), outline, now).await?;
    reread_piece(conn, (workstream.id, id)).await
}

/// Writes the word of the person on a piece (WKS-006), also after a merge: the hub merges nothing
/// yet (WK10), so each merge is one of a person, and the link to it can be wrong.
///
/// # Errors
/// `NoPiece`.
pub async fn decide_piece(
    conn: &mut PgConnection,
    id: WorkstreamPieceId,
    standing: Standing,
    now: DateTime<Utc>,
) -> Result<(Workstream, Piece), Error> {
    let (workstream, _) = locked_piece(conn, id).await?;
    store::set_standing(&mut *conn, id, standing, now).await?;
    reread_piece(conn, (workstream.id, id)).await
}

/// Gives the pieces a new order (WKS-008).
///
/// # Errors
/// `NotFound`, `Stale`, or `Invalid` unless `pieces` names each piece one time.
pub async fn order(
    conn: &mut PgConnection,
    (id, revision): (WorkstreamId, i32),
    pieces: &[WorkstreamPieceId],
    now: DateTime<Utc>,
) -> Result<Workstream, Error> {
    let workstream = at_revision(conn, id, revision).await?;
    let named: HashSet<WorkstreamPieceId> = pieces.iter().copied().collect();
    let each_once = pieces.len() == workstream.pieces.len()
        && workstream
            .pieces
            .iter()
            .all(|piece| named.contains(&piece.id));
    if !each_once {
        let words = "Name each piece of the workstream one time.";
        return Err(Error::invalid("pieces", words));
    }
    store::order(conn, id, pieces, now).await?;
    reread(conn, id).await
}

/// The answer that the person chose, with a reason.
pub struct Answer<'a> {
    pub answer: &'a str,
    pub reason: Option<&'a str>,
}

/// Answers an open question, or changes a decision, which marks each piece that used it and is not
/// finished (WKS-023, WKS-024). The current revision is needed, so an answer is used one time.
///
/// # Errors
/// `NoDecision`, `Stale`, or `Invalid` for an answer that is not an option or a refused reason.
pub async fn decide_question(
    conn: &mut PgConnection,
    (id, revision): (WorkstreamDecisionId, i32),
    chosen: &Answer<'_>,
    now: DateTime<Utc>,
) -> Result<(Workstream, Decision), Error> {
    if let Some(message) = chosen.reason.and_then(definition::reason_refusal) {
        return Err(Error::invalid("reason", message));
    }
    let of = store::workstream_of_decision(&mut *conn, id).await?;
    let workstream = store::lock(conn, of.ok_or(Error::NoDecision)?).await?;
    let workstream = workstream.ok_or(Error::NoDecision)?;
    let before = decision_of(&workstream, id)?;
    if before.revision != revision {
        return Err(Error::Stale);
    }
    if !before.options.iter().any(|option| option == chosen.answer) {
        return Err(Error::invalid("answer", "Choose one of the options."));
    }
    let different = (before.answer.as_deref()).is_some_and(|answer| answer != chosen.answer);
    store::decide(&mut *conn, id, (chosen.answer, chosen.reason), now).await?;
    if different {
        store::decision_changed(&mut *conn, id).await?;
    }
    let after = reread(conn, workstream.id).await?;
    let decision = decision_of(&after, id)?;
    Ok((after, decision))
}

fn decision_of(workstream: &Workstream, id: WorkstreamDecisionId) -> Result<Decision, Error> {
    let found = (workstream.decisions.iter()).find(|decision| decision.id == id);
    found.cloned().ok_or(Error::NoDecision)
}
