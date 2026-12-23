//! The marks of the shelves in the summaries, and which of them wait for their device.

use chrono::{DateTime, Utc};
use daemon_core::wire::{AskedMarks, MOST_ASKED_MARKS, ThreadMarks};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::ids::DeviceId;

/// The marks of the thread `id` and its newest known prompt, locked for a change.
pub(in crate::fleet::agent_threads) async fn held(
    tx: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(ThreadMarks, Option<DateTime<Utc>>)>, sqlx::Error> {
    let held: Option<(Json<ThreadMarks>, _)> = sqlx::query_as(
        "SELECT marks, prompted_at FROM agent_threads.summaries WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(tx)
    .await?;
    Ok(held.map(|(Json(marks), prompted)| (marks, prompted)))
}

/// Keeps the marks that a person made at `at`, and asks the device of the thread to take them. A
/// thread on the hub has no device to ask.
pub(in crate::fleet::agent_threads) async fn ask(
    tx: &mut PgConnection,
    id: Uuid,
    marks: ThreadMarks,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.summaries
         SET marks = $2, marks_asked_at = CASE WHEN device_id IS NOT NULL THEN $3::timestamptz END
         WHERE id = $1",
    )
    .bind(id)
    .bind(Json(marks))
    .bind(at)
    .execute(tx)
    .await?;
    Ok(())
}

/// The marks asked of `device` after `since` that it does not hold yet, newest first.
pub(in crate::fleet::agent_threads) async fn asked(
    pool: &PgPool,
    device: DeviceId,
    since: DateTime<Utc>,
) -> Result<Vec<AskedMarks>, sqlx::Error> {
    let rows: Vec<(Uuid, Json<ThreadMarks>)> = sqlx::query_as(
        "SELECT runner_id, marks FROM agent_threads.summaries
         WHERE device_id = $1 AND marks_asked_at > $2
         ORDER BY marks_asked_at DESC LIMIT $3",
    )
    .bind(device)
    .bind(since)
    .bind(i64::try_from(MOST_ASKED_MARKS).unwrap_or(i64::MAX))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(runner_id, Json(marks))| AskedMarks { runner_id, marks })
        .collect())
}

/// Takes the marks that the device of the thread keeps, last changed at `changed`, unless a newer
/// one asked after `since` waits for the device.
pub(super) async fn follow(
    tx: &mut PgConnection,
    id: Uuid,
    (marks, changed): (ThreadMarks, Option<DateTime<Utc>>),
    since: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.summaries SET marks = $2, marks_asked_at = NULL
         WHERE id = $1 AND (marks_asked_at IS NULL OR marks_asked_at <= GREATEST($3, $4))",
    )
    .bind(id)
    .bind(Json(marks))
    .bind(changed)
    .bind(since)
    .execute(tx)
    .await?;
    Ok(())
}
