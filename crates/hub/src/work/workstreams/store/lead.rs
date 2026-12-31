//! Writes what a run of the lead makes (WKS-014): the binding of the run to its workstream, the keys
//! of its calls, a question, a proposal to drop a piece and the summary.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use crate::{
    ids::{WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::workstreams::{
        Error,
        lead::{calls::Question, news::MESSAGES_MAX},
    },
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
    Ok(of.flatten())
}

/// What a call with a key made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::work::workstreams) enum Thing {
    Piece(WorkstreamPieceId),
    Question(WorkstreamDecisionId),
    /// The launch of an agent of a piece.
    Start(Uuid),
}

type MadeRow = (
    Option<WorkstreamPieceId>,
    Option<WorkstreamDecisionId>,
    Option<Uuid>,
);

/// What the call `key` of `run` made before. The caller holds the lock of the workstream, so a
/// repeat at the same time comes after the first call.
pub(in crate::work::workstreams) async fn thing_of_call(
    db: impl PgExecutor<'_>,
    (run, key): (Uuid, &str),
) -> Result<Option<Thing>, Error> {
    let made: Option<MadeRow> = sqlx::query_as(
        "SELECT piece_id, decision_id, launch FROM workstreams.lead_calls \
         WHERE run = $1 AND key = $2",
    )
    .bind(run)
    .bind(key)
    .fetch_optional(db)
    .await?;
    made.map(|made| match made {
        (Some(piece), None, None) => Ok(Thing::Piece(piece)),
        (None, Some(question), None) => Ok(Thing::Question(question)),
        (None, None, Some(launch)) => Ok(Thing::Start(launch)),
        _ => Err(Error::Unreadable),
    })
    .transpose()
}

pub(in crate::work::workstreams) async fn keep_call(
    db: impl PgExecutor<'_>,
    (run, key): (Uuid, &str),
    made: Thing,
) -> Written {
    let (piece, question, launch): MadeRow = match made {
        Thing::Piece(piece) => (Some(piece), None, None),
        Thing::Question(question) => (None, Some(question), None),
        Thing::Start(launch) => (None, None, Some(launch)),
    };
    sqlx::query(
        "INSERT INTO workstreams.lead_calls (run, key, piece_id, decision_id, launch) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(run)
    .bind(key)
    .bind(piece)
    .bind(question)
    .bind(launch)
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

/// Whether `run` was started for a workstream, and that workstream while it exists.
pub(in crate::work::workstreams) async fn binding(
    db: impl PgExecutor<'_>,
    run: Uuid,
) -> Result<Option<Option<WorkstreamId>>, Error> {
    let of = sqlx::query_scalar("SELECT workstream_id FROM workstreams.lead_runs WHERE run = $1")
        .bind(run)
        .fetch_optional(db)
        .await?;
    Ok(of)
}

/// Keeps the facts that the prompt of `run` tells.
pub(in crate::work::workstreams) async fn tell_run(
    db: impl PgExecutor<'_>,
    run: Uuid,
    facts: &[String],
) -> Written {
    sqlx::query("UPDATE workstreams.lead_runs SET facts = $2 WHERE run = $1")
        .bind(run)
        .bind(facts)
        .execute(db)
        .await?;
    Ok(())
}

pub(in crate::work::workstreams) async fn remove_lead_run(
    db: impl PgExecutor<'_>,
    run: Uuid,
) -> Written {
    sqlx::query("DELETE FROM workstreams.lead_runs WHERE run = $1")
        .bind(run)
        .execute(db)
        .await?;
    Ok(())
}

/// The facts that the lead of the workstream knows.
pub(in crate::work::workstreams) async fn known(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<Vec<String>, Error> {
    let known = sqlx::query_scalar("SELECT known FROM workstreams.workstreams WHERE id = $1")
        .bind(of)
        .fetch_optional(db)
        .await?;
    Ok(known.unwrap_or_default())
}

pub(in crate::work::workstreams) async fn know(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
    known: &[String],
) -> Written {
    sqlx::query("UPDATE workstreams.workstreams SET known = $2 WHERE id = $1")
        .bind(of)
        .bind(known)
        .execute(db)
        .await?;
    Ok(())
}

/// The launch of `run` is queued: the lead knows the facts of its prompt, and has its messages.
pub(in crate::work::workstreams) async fn know_of_run(
    conn: &mut PgConnection,
    run: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let active = sqlx::query(
        "UPDATE workstreams.workstreams AS one SET known = run.facts \
         FROM workstreams.lead_runs AS run WHERE run.run = $1 AND one.id = run.workstream_id \
         AND one.state = 'active'",
    )
    .bind(run)
    .execute(&mut *conn)
    .await?;
    if active.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE workstreams.messages AS message SET given_at = $2 \
         FROM workstreams.lead_runs AS run WHERE run.run = $1 \
         AND message.workstream_id = run.workstream_id AND message.given_at IS NULL \
         AND 'message:' || message.id::text = ANY(run.facts)",
    )
    .bind(run)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(active.rows_affected() == 1)
}

/// No program ran for `run`: its lead knows none of its facts, and its messages wait
/// again. A second call changes nothing.
pub(in crate::work::workstreams) async fn forget_run(db: &PgPool, run: Uuid) -> Written {
    let mut tx = db.begin().await?;
    // The workstream first, as each other change of it.
    sqlx::query(
        "UPDATE workstreams.workstreams AS one SET known = \
             ARRAY(SELECT word FROM unnest(one.known) AS word WHERE word <> ALL(run.facts)) \
         FROM workstreams.lead_runs AS run WHERE run.run = $1 AND one.id = run.workstream_id",
    )
    .bind(run)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE workstreams.messages AS message SET given_at = NULL \
         FROM workstreams.lead_runs AS run WHERE run.run = $1 \
         AND message.workstream_id = run.workstream_id \
         AND 'message:' || message.id::text = ANY(run.facts)",
    )
    .bind(run)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE workstreams.lead_runs SET facts = '{}' WHERE run = $1")
        .bind(run)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// A message of the person that no run has got. It has no `Debug`: it is text of the person.
#[derive(sqlx::FromRow)]
pub(in crate::work::workstreams) struct Message {
    pub id: Uuid,
    pub text: String,
}

/// The messages of the next prompt, the oldest first.
pub(in crate::work::workstreams) async fn messages(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<Vec<Message>, Error> {
    let messages = sqlx::query_as(
        "SELECT id, text FROM workstreams.messages WHERE workstream_id = $1 AND given_at IS NULL \
         ORDER BY written_at, id LIMIT $2",
    )
    .bind(of)
    .bind(i64::try_from(MESSAGES_MAX).unwrap_or(i64::MAX))
    .fetch_all(db)
    .await?;
    Ok(messages)
}
