//! Writes the pull request of a piece: the link of the person and what GitHub said of it. The
//! caller holds the lock of the workstream.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use crate::{
    ids::{WorkstreamId, WorkstreamPieceId},
    work::workstreams::{
        Error,
        model::{Found, Merged, Reading, Seen},
    },
};

const fn merged(seen: Option<&Seen>) -> Option<&Merged> {
    match seen {
        Some(Seen::Merged(merged)) => Some(merged),
        _ => None,
    }
}

/// Puts the pull request in the place of the one before, with its facts.
///
/// # Errors
/// `PullRequestTaken` when it belongs to a different piece.
pub(in crate::work::workstreams) async fn link_pull_request(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
    found: &Found,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let merged = merged(Some(&found.seen));
    sqlx::query(
        "UPDATE workstreams.pieces SET pull_request_number = $2, pull_request_state = $3, \
         merged_base = $4, merged_into_default = $5, merged_sha = $6, merge_finishes = false, \
         pull_request_revision = pull_request_revision + 1, pull_request_seen_at = $7, \
         changed_at = $7 WHERE id = $1",
    )
    .bind(piece)
    .bind(found.number)
    .bind(found.seen.as_str())
    .bind(merged.map(|merged| &merged.base))
    .bind(merged.is_some_and(|merged| merged.into_default))
    .bind(merged.and_then(|merged| merged.commit.as_ref()))
    .bind(now)
    .execute(db)
    .await
    .map_err(|error| match error.as_database_error() {
        Some(refused) if refused.is_unique_violation() => Error::PullRequestTaken,
        _ => Error::Database(error),
    })?;
    Ok(())
}

/// Stores the reads of pieces of `of`. A read whose pull request got a different link or a
/// different read in the meantime writes nothing. `changed_at` moves only with a new fact.
pub(in crate::work::workstreams) async fn see(
    conn: &mut PgConnection,
    of: WorkstreamId,
    readings: &[Reading],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let facts = || readings.iter().map(|reading| reading.seen.as_ref());
    let pieces: Vec<WorkstreamPieceId> = readings.iter().map(|reading| reading.piece).collect();
    let before: Vec<i32> = readings.iter().map(|reading| reading.before).collect();
    let states: Vec<Option<&str>> = facts().map(|seen| seen.map(Seen::as_str)).collect();
    let bases: Vec<Option<&str>> = (facts().map(merged))
        .map(|merged| Some(merged?.base.as_str()))
        .collect();
    let into_default: Vec<bool> = (facts().map(merged))
        .map(|merged| merged.is_some_and(|merged| merged.into_default))
        .collect();
    let commits: Vec<Option<&str>> = (facts().map(merged))
        .map(|merged| merged?.commit.as_deref())
        .collect();
    sqlx::query(
        "UPDATE workstreams.pieces AS piece SET \
         pull_request_state = COALESCE(read.state, piece.pull_request_state), \
         merged_base = read.base, merged_into_default = read.into_default, \
         merged_sha = read.commit, pull_request_revision = piece.pull_request_revision + 1, \
         pull_request_seen_at = $8, \
         changed_at = CASE WHEN read.state IS NULL THEN piece.changed_at ELSE $8 END \
         FROM unnest($2::uuid[], $3::int[], $4::text[], $5::text[], $6::bool[], $7::text[]) \
         AS read (id, revision, state, base, into_default, commit) \
         WHERE piece.id = read.id AND piece.workstream_id = $1 \
         AND piece.pull_request_revision = read.revision \
         AND piece.pull_request_state IS DISTINCT FROM 'merged'",
    )
    .bind(of)
    .bind(pieces)
    .bind(before)
    .bind(states)
    .bind(bases)
    .bind(into_default)
    .bind(commits)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Finishes each piece whose merge went into a branch of `merges` for its repository, or into the
/// default branch when `merges` has none for it (WKS-006, WKS-034).
pub(in crate::work::workstreams) async fn finish_merged(
    db: impl PgExecutor<'_>,
    of: WorkstreamId,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE workstreams.pieces AS piece SET merge_finishes = true \
         WHERE piece.workstream_id = $1 AND piece.pull_request_state = 'merged' \
         AND NOT piece.merge_finishes \
         AND COALESCE((SELECT bool_or(merge.branch = piece.merged_base) \
             FROM workstreams.merges AS merge WHERE merge.workstream_id = $1 \
             AND merge.repository_id = piece.repository_id), piece.merged_into_default)",
    )
    .bind(of)
    .execute(db)
    .await?;
    Ok(())
}
