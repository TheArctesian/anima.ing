//! What a device or the runner of the hub says of its threads, written to the summaries (TH20). A
//! daemon that names no prompt is given one when its thread leaves its rest; work that goes on
//! after an answer to a request is no prompt. The newest work of a thread never moves back: a
//! runner that forgot it names the start of the thread. It is never later than the clock of the
//! hub, or a device whose clock ran ahead would hold its thread first in each list.

use chrono::{DateTime, Utc};
use daemon_core::wire::{ThreadSummaries, ThreadSummary, ThreadSummaryReceipt};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{fleet::agent_threads::marks, ids::DeviceId};

pub(in crate::fleet::agent_threads) async fn record_count(
    tx: &mut PgConnection,
    device: DeviceId,
    batch: &ThreadSummaries,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "WITH written AS (
            INSERT INTO agent_threads.counts AS old (device_id, count, revision)
            VALUES ($1, $2, $3)
            ON CONFLICT (device_id) DO UPDATE SET count = EXCLUDED.count, revision = EXCLUDED.revision
            WHERE old.revision < EXCLUDED.revision
            RETURNING revision
        )
        SELECT revision FROM written
        UNION ALL
        SELECT revision FROM agent_threads.counts
        WHERE device_id = $1 AND NOT EXISTS (SELECT 1 FROM written)",
    )
    .bind(device)
    .bind(i64::from(batch.count))
    .bind(batch.count_revision)
    .fetch_one(tx)
    .await
}

pub(in crate::fleet::agent_threads) async fn record_summary(
    tx: &mut PgConnection,
    device: DeviceId,
    row: &ThreadSummary,
    now: DateTime<Utc>,
) -> Result<ThreadSummaryReceipt, sqlx::Error> {
    let started = row.started_at.min(now);
    let worked = row.activity_at.min(now).max(started);
    let (id, revision) = sqlx::query_as::<_, (Uuid, i64)>(
        "WITH written AS (
            INSERT INTO agent_threads.summaries AS old (
                id, device_id, runner_id, program, state, title, started_at, activity_at,
                repository, revision, prompted_at, first_published_at
            )
            VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, clock_timestamp())
            ON CONFLICT (device_id, runner_id) DO UPDATE SET
                program = EXCLUDED.program, state = EXCLUDED.state, title = EXCLUDED.title,
                started_at = EXCLUDED.started_at,
                activity_at = GREATEST(old.activity_at, EXCLUDED.activity_at),
                repository = EXCLUDED.repository, revision = EXCLUDED.revision,
                prompted_at = COALESCE(EXCLUDED.prompted_at, CASE
                    WHEN old.state IN ('idle', 'stopped')
                        AND EXCLUDED.state IN ('starting', 'working', 'needs_you')
                    THEN EXCLUDED.activity_at ELSE old.prompted_at END)
            WHERE old.revision < EXCLUDED.revision
            RETURNING id, revision
        )
        SELECT id, revision FROM written
        UNION ALL
        SELECT id, revision FROM agent_threads.summaries
        WHERE device_id = $1 AND runner_id = $2 AND NOT EXISTS (SELECT 1 FROM written)",
    )
    .bind(device)
    .bind(row.runner_id)
    .bind(&row.program)
    .bind(&row.state)
    .bind(&row.title)
    .bind(started)
    .bind(worked)
    .bind(row.repository.as_deref())
    .bind(row.revision)
    .bind(row.prompted_at)
    .fetch_one(&mut *tx)
    .await?;
    // A device that sends no marks leaves the ones here as they are.
    if let Some(marks) = row.marks.filter(|_| revision == row.revision) {
        let changed = marks::kept(marks).changed_at();
        super::marks::follow(tx, id, (marks, changed), marks::waits_since(now)).await?;
    }
    crate::fleet::agent_threads::remote::published(tx, device.into(), row.runner_id).await?;
    Ok(ThreadSummaryReceipt {
        runner_id: row.runner_id,
        id,
        revision,
    })
}

/// Writes the summary of the thread of a run on the hub: its ID is the ID of the run (its runner
/// ID), and it has no device (R-778). An older revision changes nothing.
pub(in crate::fleet::agent_threads) async fn record_hub_summary(
    tx: &mut PgConnection,
    row: &ThreadSummary,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO agent_threads.summaries AS old (
            id, device_id, placement, runner_id, program, state, title, started_at, activity_at,
            repository, revision, prompted_at, first_published_at
        )
        VALUES ($1, NULL, 'hub', $1, $2, $3, $4, $5, $6, $7, $8, $9, clock_timestamp())
        ON CONFLICT (runner_id) WHERE placement = 'hub' DO UPDATE SET
            program = EXCLUDED.program, state = EXCLUDED.state, title = EXCLUDED.title,
            started_at = EXCLUDED.started_at,
                activity_at = GREATEST(old.activity_at, EXCLUDED.activity_at),
            repository = EXCLUDED.repository, revision = EXCLUDED.revision,
                prompted_at = COALESCE(EXCLUDED.prompted_at, CASE
                    WHEN old.state IN ('idle', 'stopped')
                        AND EXCLUDED.state IN ('starting', 'working', 'needs_you')
                    THEN EXCLUDED.activity_at ELSE old.prompted_at END)
        WHERE old.revision < EXCLUDED.revision",
    )
    .bind(row.runner_id)
    .bind(&row.program)
    .bind(&row.state)
    .bind(&row.title)
    .bind(row.started_at)
    .bind(row.activity_at)
    .bind(row.repository.as_deref())
    .bind(row.revision)
    .bind(row.prompted_at)
    .execute(tx)
    .await?;
    Ok(())
}
