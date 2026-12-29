//! Writes what a run of the lead makes (WKS-014): the binding of the run to its workstream, the keys
//! of its calls, a question, a proposal to drop a piece and the summary.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    ids::{WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::workstreams::{Error, lead::calls::Question},
};

type Written = Result<(), Error>;

/// Binds `run` to the workstream that it leads.
pub(in crate::work::workstreams) async fn add_lead_run(
    db: impl PgExecutor<'_>,
    run: Uuid,
    of: WorkstreamId,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query(
        "INSERT INTO workstreams.lead_runs (run, workstream_id, started_at) VALUES ($1, $2, $3)",
    )
    .bind(run)
    .bind(of)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// The workstream that `run` was started to lead.
pub(in crate::work::workstreams) async fn workstream_of_run(
    db: impl PgExecutor<'_>,
    run: Uuid,
) -> Result<Option<WorkstreamId>, Error> {
    let of = sqlx::query_scalar("SELECT workstream_id FROM workstreams.lead_runs WHERE run = $1")
        .bind(run)
        .fetch_optional(db)
        .await?;
    Ok(of)
}

/// What a call with a key made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::work::workstreams) enum Thing {
    Piece(WorkstreamPieceId),
    Question(WorkstreamDecisionId),
}

/// What the call `key` of `run` made before. The caller holds the lock of the workstream, so a
/// repeat at the same time comes after the first call.
pub(in crate::work::workstreams) async fn thing_of_call(
    db: impl PgExecutor<'_>,
    (run, key): (Uuid, &str),
) -> Result<Option<Thing>, Error> {
    let made: Option<(Option<WorkstreamPieceId>, Option<WorkstreamDecisionId>)> = sqlx::query_as(
        "SELECT piece_id, decision_id FROM workstreams.lead_calls WHERE run = $1 AND key = $2",
    )
    .bind(run)
    .bind(key)
    .fetch_optional(db)
    .await?;
    made.map(|made| match made {
        (Some(piece), None) => Ok(Thing::Piece(piece)),
        (None, Some(question)) => Ok(Thing::Question(question)),
        _ => Err(Error::Unreadable),
    })
    .transpose()
}

pub(in crate::work::workstreams) async fn keep_call(
    db: impl PgExecutor<'_>,
    (run, key): (Uuid, &str),
    made: Thing,
) -> Written {
    let (piece, question) = match made {
        Thing::Piece(piece) => (Some(piece), None),
        Thing::Question(question) => (None, Some(question)),
    };
    sqlx::query(
        "INSERT INTO workstreams.lead_calls (run, key, piece_id, decision_id) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(run)
    .bind(key)
    .bind(piece)
    .bind(question)
    .execute(db)
    .await?;
    Ok(())
}

/// Adds an open question with the pieces that wait for it.
pub(in crate::work::workstreams) async fn ask(
    conn: &mut PgConnection,
    (of, id): (WorkstreamId, WorkstreamDecisionId),
    question: &Question,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query(
        "INSERT INTO workstreams.decisions (id, workstream_id, revision, question, options, \
         recommendation, asked_at) VALUES ($1, $2, 1, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(of)
    .bind(&question.question)
    .bind(&question.options)
    .bind(&question.recommendation)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO workstreams.decision_pieces (decision_id, piece_id) \
         SELECT $1, unnest($2::uuid[])",
    )
    .bind(id)
    .bind(&question.pieces)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::work::workstreams) async fn propose_drop(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
    reason: &str,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query("UPDATE workstreams.pieces SET drop_proposed = $2, changed_at = $3 WHERE id = $1")
        .bind(piece)
        .bind(reason)
        .bind(now)
        .execute(db)
        .await?;
    Ok(())
}

/// Replaces the summary. The revision stays: a save of the person does not touch the summary.
pub(in crate::work::workstreams) async fn summarise(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
    text: &str,
    now: DateTime<Utc>,
) -> Written {
    sqlx::query("UPDATE workstreams.workstreams SET summary = $2, summary_at = $3 WHERE id = $1")
        .bind(of)
        .bind(text)
        .bind(now)
        .execute(db)
        .await?;
    Ok(())
}
