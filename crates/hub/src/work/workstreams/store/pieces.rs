//! Writes the pieces, their links and the decisions.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    ids::{WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::workstreams::{
        Error,
        model::{Outline, Standing},
    },
};

type Written = Result<(), Error>;

/// The piece that `request` made, and its workstream.
pub(in crate::work::workstreams) async fn piece_of_request(
    db: impl PgExecutor<'_>,
    request: Uuid,
) -> Result<Option<(WorkstreamId, WorkstreamPieceId)>, Error> {
    let made =
        sqlx::query_as("SELECT workstream_id, id FROM workstreams.pieces WHERE request = $1")
            .bind(request)
            .fetch_optional(db)
            .await?;
    Ok(made)
}

/// Who writes a new piece.
#[derive(Clone, Copy)]
pub(in crate::work::workstreams) enum Author<'a> {
    /// The person, with the ID of the request: the piece is accepted.
    Person { request: Uuid },
    /// The lead, with the sentence that says which part of the brief it serves (WKS-033): the
    /// piece is proposed.
    Lead { serves: &'a str },
}

/// Adds a piece after the others. `RequestTaken` when the request of the person made a piece of a
/// different workstream at the same time.
pub(in crate::work::workstreams) async fn add_piece(
    conn: &mut PgConnection,
    (of, id, author): (WorkstreamId, WorkstreamPieceId, Author<'_>),
    outline: &Outline,
    now: DateTime<Utc>,
) -> Written {
    let (request, serves, standing) = match author {
        Author::Person { request } => (Some(request), None, Standing::Accepted),
        Author::Lead { serves } => (None, Some(serves), Standing::Proposed),
    };
    sqlx::query(
        "INSERT INTO workstreams.pieces (id, workstream_id, request, position, title, \
         description, finish_line, standing, repository_id, created_at, changed_at, serves, \
         by_lead) SELECT $2, $1, $3, COALESCE(max(position), 0) + 1, $4, $5, $6, $9, $7, $8, $8, \
         $10, $10::text IS NOT NULL FROM workstreams.pieces WHERE workstream_id = $1",
    )
    .bind(of)
    .bind(id)
    .bind(request)
    .bind(&outline.title)
    .bind(&outline.description)
    .bind(&outline.finish_line)
    .bind(outline.repository)
    .bind(now)
    .bind(standing.as_str())
    .bind(serves)
    .execute(&mut *conn)
    .await
    .map_err(|error| match error.as_database_error() {
        Some(refused) if refused.is_unique_violation() => Error::RequestTaken,
        _ => Error::Database(error),
    })?;
    sqlx::query(
        "INSERT INTO workstreams.piece_waits (piece_id, waits_for) SELECT $1, unnest($2::uuid[])",
    )
    .bind(id)
    .bind(&outline.waits_for)
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes the word of the person, which answers a proposal of the lead to drop the piece. An
/// accepted piece is accepted as things are now, so its notes of a changed decision and a changed
/// brief go (WKS-024, WKS-032).
pub(in crate::work::workstreams) async fn set_standing(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
    standing: Standing,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query(
        "UPDATE workstreams.pieces SET standing = $2, changed_at = $3, \
         drop_proposed = NULL, decision_changed = decision_changed AND $2 <> 'accepted', \
         brief_changed = brief_changed AND $2 <> 'accepted' WHERE id = $1",
    )
    .bind(piece)
    .bind(standing.as_str())
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// Gives the pieces the order of `pieces`, as the person wants it, and adds 1 to the revision of the
/// workstream.
pub(in crate::work::workstreams) async fn order(
    conn: &mut PgConnection,
    of: WorkstreamId,
    pieces: &[WorkstreamPieceId],
    now: DateTime<Utc>,
) -> Written {
    place(&mut *conn, of, pieces).await?;
    sqlx::query(
        "UPDATE workstreams.workstreams SET revision = revision + 1, changed_at = $2 WHERE id = $1",
    )
    .bind(of)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Gives the pieces the order of `pieces`. The revision stays: an agent that moves pieces must not
/// make a pause or a change of the person stale.
pub(in crate::work::workstreams) async fn place(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
    pieces: &[WorkstreamPieceId],
) -> Written {
    sqlx::query(
        "UPDATE workstreams.pieces AS piece SET position = chosen.position \
         FROM unnest($2::uuid[]) WITH ORDINALITY AS chosen (id, position) \
         WHERE piece.id = chosen.id AND piece.workstream_id = $1",
    )
    .bind(of)
    .bind(pieces)
    .execute(db)
    .await?;
    Ok(())
}

pub(in crate::work::workstreams) async fn link_thread(
    conn: &mut PgConnection,
    piece: WorkstreamPieceId,
    thread: Uuid,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query(
        "INSERT INTO workstreams.piece_threads (piece_id, thread_id, linked_at) \
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(piece)
    .bind(thread)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE workstreams.pieces SET changed_at = $2 WHERE id = $1")
        .bind(piece)
        .bind(now)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::work::workstreams) async fn link_issue(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
    number: i32,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query("UPDATE workstreams.pieces SET issue_number = $2, changed_at = $3 WHERE id = $1")
        .bind(piece)
        .bind(number)
        .bind(now)
        .execute(db)
        .await?;
    Ok(())
}

/// Marks each piece that started and is not finished: its brief is a different one (WKS-032).
pub(in crate::work::workstreams) async fn brief_changed(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Written {
    sqlx::query(
        "UPDATE workstreams.pieces AS piece SET brief_changed = true \
         WHERE workstream_id = $1 AND standing NOT IN ('dropped', 'done') \
         AND NOT merge_finishes AND EXISTS \
         (SELECT 1 FROM workstreams.piece_threads WHERE piece_id = piece.id)",
    )
    .bind(of)
    .execute(db)
    .await?;
    Ok(())
}

/// Marks each piece that is not finished and that used the decision (WKS-024).
pub(in crate::work::workstreams) async fn decision_changed(
    db: impl PgExecutor<'_>,
    decision: WorkstreamDecisionId,
) -> Written {
    sqlx::query(
        "UPDATE workstreams.pieces AS piece SET decision_changed = true \
         FROM workstreams.decision_pieces AS used \
         WHERE used.decision_id = $1 AND used.piece_id = piece.id \
         AND standing NOT IN ('dropped', 'done') AND NOT merge_finishes",
    )
    .bind(decision)
    .execute(db)
    .await?;
    Ok(())
}

/// Writes the answer of the person, which is then no decision of the lead.
pub(in crate::work::workstreams) async fn decide(
    db: impl PgExecutor<'_>,
    decision: WorkstreamDecisionId,
    (answer, reason): (&str, Option<&str>),
    now: DateTime<Utc>,
) -> Written {
    sqlx::query(
        "UPDATE workstreams.decisions SET answer = $2, reason = $3, by_lead = false, \
         decided_at = $4, revision = revision + 1 WHERE id = $1",
    )
    .bind(decision)
    .bind(answer)
    .bind(reason)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}
