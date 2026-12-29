pub(super) mod marks;
pub(super) mod publication;
pub(super) mod turns;

use daemon_core::wire::ThreadEntry;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::model::{Entry, Filter, Summary};
use crate::ids::DeviceId;

/// The columns of a [`Summary`], with the newest `asked` entry of a question that no later entry closed while
/// the thread needs the person (TH185). A `closed` entry names the request; an `open_requests`
/// entry lists each request that is still open.
macro_rules! summary_select {
    () => {
        "SELECT s.id, s.device_id, s.program, s.state, s.title, s.started_at, s.activity_at,
                s.repository, COALESCE(s.prompted_at, s.started_at) AS prompted_at, s.marks,
                asked.content AS asked
         FROM agent_threads.summaries s
         LEFT JOIN LATERAL (
            SELECT e.content FROM agent_threads.entries e
            WHERE s.state = 'needs_you' AND e.thread_id = s.id
              AND e.content ->> 'change' = 'asked'
              AND e.content #>> '{detail,kind}' = 'question'
              AND NOT EXISTS (
                SELECT 1 FROM agent_threads.entries later
                WHERE later.thread_id = e.thread_id AND later.sequence > e.sequence
                  AND ((later.content ->> 'change' = 'closed'
                        AND later.content ->> 'request' = e.content ->> 'request')
                    OR (later.content ->> 'change' = 'open_requests'
                        AND NOT COALESCE(later.content -> 'requests'
                            @> jsonb_build_array(e.content ->> 'request'), false))))
            ORDER BY e.sequence DESC LIMIT 1
         ) asked ON true"
    };
}

pub(super) async fn list(
    pool: &PgPool,
    filter: Filter,
    limit: i64,
) -> Result<Vec<Summary>, sqlx::Error> {
    let (at, id) = filter.after.unzip();
    sqlx::query_as(concat!(
        summary_select!(),
        " WHERE ($1::uuid IS NULL OR device_id = $1)
           AND ($2::text IS NULL OR program = $2)
           AND ($3::text IS NULL OR repository = $3)
           AND ($4::text IS NULL OR state = $4)
           AND ($5::timestamptz IS NULL OR (activity_at, id) < ($5, $6))
         ORDER BY activity_at DESC, id DESC LIMIT $7"
    ))
    .bind(filter.device)
    .bind(filter.program)
    .bind(filter.project)
    .bind(filter.state)
    .bind(at)
    .bind(id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub(super) async fn summary(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<Summary>, sqlx::Error> {
    sqlx::query_as(concat!(summary_select!(), " WHERE id = $1"))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
}

pub(super) async fn entries<'e>(
    db: impl sqlx::Executor<'e, Database = Postgres>,
    id: Uuid,
    after: i64,
) -> Result<Vec<Entry>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sequence, content FROM agent_threads.entries
         WHERE thread_id = $1 AND sequence > $2 ORDER BY sequence LIMIT 64",
    )
    .bind(id)
    .bind(after)
    .fetch_all(db)
    .await
}

/// The 64 entries just before the sequence `before`, oldest first.
pub(super) async fn entries_before<'e>(
    db: impl sqlx::Executor<'e, Database = Postgres>,
    id: Uuid,
    before: i64,
) -> Result<Vec<Entry>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sequence, content FROM (
            SELECT sequence, content FROM agent_threads.entries
            WHERE thread_id = $1 AND sequence < $2 ORDER BY sequence DESC LIMIT 64
         ) AS earlier ORDER BY sequence",
    )
    .bind(id)
    .bind(before)
    .fetch_all(db)
    .await
}

pub(super) async fn snapshot(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<(Summary, Vec<Entry>)>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let Some(summary) = summary(&mut tx, id).await? else {
        return Ok(None);
    };
    let entries = entries_before(&mut *tx, id, i64::MAX).await?;
    tx.commit().await?;
    Ok(Some((summary, entries)))
}

/// The text of the last message of the agent itself (not of a sub agent) in the thread `id` of
/// `device` (`None` for a thread on the hub), when no request to the person comes after it: a
/// node's `asked`, or the `request` that the runner of the hub keeps as said.
pub(super) async fn final_message(
    pool: &PgPool,
    id: Uuid,
    device: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT m.content #>> '{event,text}'
         FROM agent_threads.summaries s
         JOIN LATERAL (
            SELECT e.sequence, e.content FROM agent_threads.entries e
            WHERE e.thread_id = s.id AND e.content ->> 'change' = 'said'
              AND e.content #>> '{event,kind}' = 'message'
              AND e.content #>> '{event,parent}' IS NULL
            ORDER BY e.sequence DESC LIMIT 1
         ) m ON true
         WHERE s.id = $1 AND s.device_id IS NOT DISTINCT FROM $2
           AND NOT EXISTS (
            SELECT 1 FROM agent_threads.entries later
            WHERE later.thread_id = s.id AND later.sequence > m.sequence
              AND (later.content ->> 'change' = 'asked'
                OR (later.content ->> 'change' = 'said'
                    AND later.content #>> '{event,kind}' = 'request')))",
    )
    .bind(id)
    .bind(device)
    .fetch_optional(pool)
    .await
    .map(Option::flatten)
}

pub(super) async fn last_sequence(conn: &mut PgConnection, id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(max(sequence), 0) FROM agent_threads.entries WHERE thread_id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await
}

pub(super) async fn insert_entry(
    conn: &mut PgConnection,
    thread: Uuid,
    entry: &ThreadEntry,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO agent_threads.entries (thread_id, sequence, content) VALUES ($1, $2, $3)",
    )
    .bind(thread)
    .bind(entry.sequence)
    .bind(&entry.content)
    .execute(conn)
    .await?;
    Ok(())
}

/// The count of active threads of Code on each of `devices` that has one: the threads that start,
/// work or wait for the person, and the launches that wait for a thread (THR-291).
pub(super) async fn active_threads(
    db: &PgPool,
    devices: &[Uuid],
) -> Result<Vec<(Uuid, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT device.id, (
            (SELECT count(*) FROM agent_threads.summaries s
             WHERE s.device_id = device.id AND s.state IN ('starting', 'working', 'needs_you'))
          + (SELECT count(*) FROM agent_threads.launches l
             WHERE l.device_id = device.id AND l.thread_id IS NULL AND l.evidence IS NULL
               AND NOT l.retired AND NOT l.withdrawn))::bigint
         FROM unnest($1::uuid[]) AS device(id)",
    )
    .bind(devices)
    .fetch_all(db)
    .await
}

pub(super) async fn at_work(db: &PgPool, device: DeviceId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM agent_threads.summaries
         WHERE device_id = $1 AND state NOT IN ('idle', 'stopped'))",
    )
    .bind(device)
    .fetch_one(db)
    .await
}

/// The state of each of `threads` that has a summary.
pub(super) async fn states(
    db: impl sqlx::PgExecutor<'_>,
    threads: &[Uuid],
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, state FROM agent_threads.summaries WHERE id = ANY($1)")
        .bind(threads)
        .fetch_all(db)
        .await
}
