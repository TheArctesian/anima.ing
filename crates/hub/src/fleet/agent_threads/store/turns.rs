//! The last turn of a thread on a node, from the summary and the entries that its daemon uploads.

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::super::model::LastTurn;
use crate::ids::DeviceId;

/// The join from each `parent` of `tree` to the threads that its agent started, as `child`: the hub learns
/// of one from the answer of the runner to `anima_thread_start` (Codex names the call `mcp`, Claude Code by
/// the server and the tool). `child` is null for a thread that the hub does not hold. `$2` is the device.
macro_rules! children {
    () => {
        r#"
            FROM tree parent
            JOIN agent_threads.entries call ON call.thread_id = parent.id
                AND call.content #>> '{event,kind}' = 'tool_call'
                AND (call.content #>> '{event,name}' ~ '^mcp__anima_thread_.*__anima_thread_start$'
                    OR (call.content #>> '{event,name}' = 'mcp'
                        AND call.content #>> '{event,input}' ~ '^anima_thread_\S+ anima_thread_start$'))
            JOIN agent_threads.entries answer ON answer.thread_id = parent.id
                AND answer.sequence > call.sequence
                AND answer.content #>> '{event,kind}' = 'tool_output'
                AND answer.content #>> '{event,id}' = call.content #>> '{event,id}'
                AND answer.content #>> '{event,failed}' = 'false'
            LEFT JOIN agent_threads.summaries child ON child.device_id = $2
                AND child.runner_id = substring(answer.content #>> '{event,output}'
                    FROM '"thread":"([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})"')::uuid
"#
    };
}

/// The last turn of the thread `id` of `device`; `None` when the hub does not hold the thread.
///
/// `tree` is the thread and each thread below it. A child is `settled` when it stopped, or when it is idle and its parent stopped or
/// worked after it: the report of each turn of a child is a later turn of its parent (THR-068). A
/// child that the hub does not hold is not settled.
pub(in crate::fleet::agent_threads) async fn last_turn(
    db: &PgPool,
    id: Uuid,
    device: DeviceId,
) -> Result<Option<LastTurn>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"WITH RECURSIVE tree AS (
            SELECT s.id, s.state, s.activity_at, true AS settled
            FROM agent_threads.summaries s WHERE s.id = $1 AND s.device_id = $2
            UNION
            SELECT child.id, child.state, child.activity_at,
                   COALESCE(child.state = 'stopped' OR (child.state = 'idle'
                       AND (parent.state = 'stopped' OR child.activity_at <= parent.activity_at)),
                       false)
"#,
        children!(),
        r#"        )
        SELECT s.state, ended.outcome, program.ended AS "end",
               EXISTS (SELECT 1 FROM agent_threads.entries later
                   WHERE later.thread_id = s.id AND later.sequence > ended.sequence
                     AND (later.content ->> 'change' = 'prompt'
                       OR later.content #>> '{event,kind}' = 'turn_started')) AS work_after,
               EXISTS (SELECT 1 FROM tree WHERE NOT settled) AS child_works
        FROM agent_threads.summaries s
        LEFT JOIN LATERAL (
            SELECT e.sequence, e.content #>> '{event,outcome}' AS outcome
            FROM agent_threads.entries e
            WHERE e.thread_id = s.id AND e.content #>> '{event,kind}' = 'turn_ended'
            ORDER BY e.sequence DESC LIMIT 1
        ) ended ON true
        LEFT JOIN LATERAL (
            SELECT CASE WHEN e.content ->> 'state' = 'stopped' THEN e.content ->> 'end' END AS ended
            FROM agent_threads.entries e
            WHERE e.thread_id = s.id AND e.content ->> 'change' = 'state' AND s.state = 'stopped'
            ORDER BY e.sequence DESC LIMIT 1
        ) program ON true
        WHERE s.id = $1 AND s.device_id = $2"#,
    ))
    .bind(id)
    .bind(device)
    .fetch_optional(db)
    .await
}

/// A thread that works, below the thread `root`.
#[derive(sqlx::FromRow)]
pub(in crate::fleet::agent_threads) struct Below {
    pub root: Uuid,
    pub id: Uuid,
}

/// Each thread below one of `roots` on `device` that does not rest, also below one that stopped.
pub(in crate::fleet::agent_threads) async fn working_below(
    conn: &mut PgConnection,
    device: Uuid,
    roots: &[Uuid],
) -> Result<Vec<Below>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"WITH RECURSIVE tree AS (
            SELECT s.id AS root, s.id, s.state
            FROM agent_threads.summaries s WHERE s.id = ANY($1) AND s.device_id = $2
            UNION
            SELECT parent.root, child.id, child.state"#,
        children!(),
        r#")
        SELECT root, id FROM tree
        WHERE id <> root AND state NOT IN ('idle', 'stopped') ORDER BY root, id"#,
    ))
    .bind(roots)
    .bind(device)
    .fetch_all(conn)
    .await
}

/// Whether the thread had a turn, or is not idle: a new one is idle before its first prompt.
pub(in crate::fleet::agent_threads) async fn began(
    db: &PgPool,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        r"SELECT EXISTS (SELECT 1 FROM agent_threads.summaries WHERE id = $1 AND state <> 'idle')
              OR EXISTS (SELECT 1 FROM agent_threads.entries WHERE thread_id = $1
                  AND content #>> '{event,kind}' IN ('turn_started', 'turn_ended'))",
    )
    .bind(id)
    .fetch_one(db)
    .await
}
