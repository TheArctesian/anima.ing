//! The agents that the lead started for the pieces (WKS-051 to WKS-053), and the messages of the person
//! to the lead (WKS-048).

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    ids::{WorkstreamId, WorkstreamPieceId},
    work::workstreams::Error,
};

/// A start whose launch did not become a thread yet, or never did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub(in crate::work::workstreams) struct PieceStart {
    pub launch: Uuid,
    #[sqlx(rename = "piece_id")]
    pub piece: WorkstreamPieceId,
    pub started_at: DateTime<Utc>,
    pub failed: bool,
}

pub(in crate::work::workstreams) async fn add_start(
    db: impl PgExecutor<'_>,
    launch: Uuid,
    piece: WorkstreamPieceId,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO workstreams.piece_starts (launch, piece_id, started_at) VALUES ($1, $2, $3)",
    )
    .bind(launch)
    .bind(piece)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// The starts of the workstream with no thread: the ones that wait, and for each piece its last one when
/// that one failed.
pub(in crate::work::workstreams) async fn starts(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<Vec<PieceStart>, Error> {
    let starts = sqlx::query_as(
        "SELECT launch, piece_id, started_at, ended IS NOT NULL AS failed FROM ( \
             SELECT DISTINCT ON (piece_id) start.* FROM workstreams.piece_starts AS start \
             JOIN workstreams.pieces AS piece ON piece.id = start.piece_id \
             WHERE piece.workstream_id = $1 ORDER BY piece_id, started_at DESC, launch DESC \
         ) AS last WHERE ended IS DISTINCT FROM 'thread'",
    )
    .bind(of)
    .fetch_all(db)
    .await?;
    Ok(starts)
}

/// Each launch that the hub made for the workstream: the runs of its lead and the agents of its pieces.
pub(in crate::work::workstreams) async fn launches(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<Vec<Uuid>, Error> {
    let launches = sqlx::query_scalar(
        "SELECT run FROM workstreams.lead_runs WHERE workstream_id = $1 \
         UNION SELECT start.launch FROM workstreams.piece_starts AS start \
         JOIN workstreams.pieces AS piece ON piece.id = start.piece_id WHERE piece.workstream_id = $1",
    )
    .bind(of)
    .fetch_all(db)
    .await?;
    Ok(launches)
}

/// Marks each of `launches` that still waits: the person stopped it, so its end is no failure of its piece.
pub(in crate::work::workstreams) async fn stop_starts(
    db: impl PgExecutor<'_>,
    launches: &[Uuid],
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE workstreams.piece_starts SET stopped = true WHERE launch = ANY($1) AND ended IS NULL",
    )
    .bind(launches)
    .execute(db)
    .await?;
    Ok(())
}

/// How many starts of the piece ended with no thread since `since`, without the ones that the person stopped.
pub(in crate::work::workstreams) async fn failed_starts(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
    since: DateTime<Utc>,
) -> Result<usize, Error> {
    let failed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM workstreams.piece_starts \
         WHERE piece_id = $1 AND ended = 'failed' AND NOT stopped AND started_at > $2",
    )
    .bind(piece)
    .bind(since)
    .fetch_one(db)
    .await?;
    Ok(usize::try_from(failed).unwrap_or(usize::MAX))
}

/// Whether `launch` starts the agent of a piece, and whether that piece still can have one: the person
/// accepted it, and its workstream is active at a level where the lead starts pieces.
pub(in crate::work::workstreams) async fn may_start(
    db: impl PgExecutor<'_>,
    launch: Uuid,
) -> Result<Option<bool>, Error> {
    let may = sqlx::query_scalar(
        "SELECT coalesce(start.ended IS NULL AND piece.standing = 'accepted' AND of.state = 'active' \
             AND of.level <> 'propose', false) \
         FROM workstreams.piece_starts AS start \
         LEFT JOIN workstreams.pieces AS piece ON piece.id = start.piece_id \
         LEFT JOIN workstreams.workstreams AS of ON of.id = piece.workstream_id \
         WHERE start.launch = $1",
    )
    .bind(launch)
    .fetch_optional(db)
    .await?;
    Ok(may)
}

/// Whether the start still waited; the caller that ended it links its thread.
pub(in crate::work::workstreams) async fn end_start(
    db: impl PgExecutor<'_>,
    launch: Uuid,
    has_thread: bool,
) -> Result<bool, Error> {
    let ended = sqlx::query(
        "UPDATE workstreams.piece_starts SET ended = $2 WHERE launch = $1 AND ended IS NULL",
    )
    .bind(launch)
    .bind(if has_thread { "thread" } else { "failed" })
    .execute(db)
    .await?;
    Ok(ended.rows_affected() == 1)
}

/// Takes back a start that no computer took, with the key of its call.
pub(in crate::work::workstreams) async fn remove_start(
    db: impl PgExecutor<'_>,
    launch: Uuid,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM workstreams.piece_starts WHERE launch = $1")
        .bind(launch)
        .execute(db)
        .await?;
    Ok(())
}

/// Adds a message of the person. `false` when the request `id` made one before.
pub(in crate::work::workstreams) async fn add_message(
    db: impl PgExecutor<'_>,
    (id, of): (Uuid, WorkstreamId),
    text: &str,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let added = sqlx::query(
        "INSERT INTO workstreams.messages (id, workstream_id, text, written_at) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (id) DO NOTHING",
    )
    .bind(id)
    .bind(of)
    .bind(text)
    .bind(now)
    .execute(db)
    .await?;
    Ok(added.rows_affected() == 1)
}

/// How many messages no run has got.
pub(in crate::work::workstreams) async fn waiting_messages(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<i64, Error> {
    let waiting = sqlx::query_scalar(
        "SELECT count(*) FROM workstreams.messages WHERE workstream_id = $1 AND given_at IS NULL",
    )
    .bind(of)
    .fetch_one(db)
    .await?;
    Ok(waiting)
}
