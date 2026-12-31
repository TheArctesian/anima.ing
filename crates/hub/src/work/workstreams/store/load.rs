//! Reads a workstream with its projects, merges, pieces and decisions.

use std::collections::HashMap;

use sqlx::{PgConnection, PgExecutor};

use super::rows::{DecisionRow, Head, MergeRow, Parts, PieceRow};
use crate::{
    ids::{BotId, ProjectId, WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::workstreams::{Error, model::Workstream},
};

const HEAD: &str = "SELECT id, revision, name, state, level, purpose, not_part_of_it, \
    finished_when, open_questions, lead_bot_id, at_once, review, merges_own_checks, \
    reads_everyone, summary, summary_at, created_at, changed_at FROM workstreams.workstreams";

const PIECES: &str = "SELECT id, workstream_id, title, description, finish_line, serves, by_lead, \
    standing, repository_id, issue_number, pull_request_number, pull_request_state, \
    pull_request_revision, pull_request_seen_at, merged_base, merged_into_default, merged_sha, \
    merge_finishes, \
    decision_changed, brief_changed, drop_proposed, changed_at, \
    ARRAY(SELECT waits_for FROM workstreams.piece_waits AS wait \
          JOIN workstreams.pieces AS other ON other.id = wait.waits_for \
          WHERE wait.piece_id = piece.id ORDER BY other.position, other.id) AS waits_for, \
    ARRAY(SELECT thread_id FROM workstreams.piece_threads AS thread \
          WHERE thread.piece_id = piece.id ORDER BY linked_at, thread_id) AS threads \
    FROM workstreams.pieces AS piece WHERE workstream_id = ANY($1) ORDER BY position, id";

const DECISIONS: &str = "SELECT id, workstream_id, revision, question, options, recommendation, \
    answer, reason, by_lead, asked_at, decided_at, \
    ARRAY(SELECT piece_id FROM workstreams.decision_pieces AS used \
          JOIN workstreams.pieces AS piece ON piece.id = used.piece_id \
          WHERE used.decision_id = decision.id ORDER BY piece.position, piece.id) AS pieces \
    FROM workstreams.decisions AS decision WHERE workstream_id = ANY($1) \
    ORDER BY (answer IS NOT NULL), asked_at DESC, id";

/// Each workstream, the newest change first.
pub(in crate::work::workstreams) async fn list(
    conn: &mut PgConnection,
) -> Result<Vec<Workstream>, Error> {
    let heads = sqlx::query_as(&format!("{HEAD} ORDER BY changed_at DESC, id"))
        .fetch_all(&mut *conn)
        .await?;
    assemble(conn, heads).await
}

pub(in crate::work::workstreams) async fn get(
    conn: &mut PgConnection,
    id: WorkstreamId,
) -> Result<Option<Workstream>, Error> {
    let heads = sqlx::query_as(&format!("{HEAD} WHERE id = $1"))
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(assemble(conn, heads).await?.pop())
}

/// The active workstreams that `bot` leads, the one with the oldest run first.
pub(in crate::work::workstreams) async fn led_by(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<Vec<Workstream>, Error> {
    let heads = sqlx::query_as(&format!(
        "{HEAD} AS one WHERE lead_bot_id = $1 AND state = 'active' ORDER BY \
         (SELECT max(started_at) FROM workstreams.lead_runs WHERE workstream_id = one.id) \
         NULLS FIRST, id"
    ))
    .bind(bot)
    .fetch_all(&mut *conn)
    .await?;
    assemble(conn, heads).await
}

/// The workstream that holds the piece.
pub(in crate::work::workstreams) async fn workstream_of_piece(
    db: impl PgExecutor<'_>,
    piece: WorkstreamPieceId,
) -> Result<Option<WorkstreamId>, Error> {
    let of = sqlx::query_scalar("SELECT workstream_id FROM workstreams.pieces WHERE id = $1")
        .bind(piece)
        .fetch_optional(db)
        .await?;
    Ok(of)
}

/// The workstream that holds the decision.
pub(in crate::work::workstreams) async fn workstream_of_decision(
    db: impl PgExecutor<'_>,
    decision: WorkstreamDecisionId,
) -> Result<Option<WorkstreamId>, Error> {
    let of = sqlx::query_scalar("SELECT workstream_id FROM workstreams.decisions WHERE id = $1")
        .bind(decision)
        .fetch_optional(db)
        .await?;
    Ok(of)
}

async fn assemble(conn: &mut PgConnection, heads: Vec<Head>) -> Result<Vec<Workstream>, Error> {
    let ids: Vec<WorkstreamId> = heads.iter().map(|head| head.id).collect();
    let mut parts = parts(conn, &ids).await?;
    heads
        .into_iter()
        .map(|head| {
            let own = parts.remove(&head.id).unwrap_or_default();
            head.with(own)
        })
        .collect()
}

async fn parts(
    conn: &mut PgConnection,
    ids: &[WorkstreamId],
) -> Result<HashMap<WorkstreamId, Parts>, Error> {
    let mut parts: HashMap<WorkstreamId, Parts> = HashMap::new();
    let projects: Vec<(WorkstreamId, ProjectId)> = sqlx::query_as(
        "SELECT workstream_id, project_id FROM workstreams.projects \
         WHERE workstream_id = ANY($1) ORDER BY position",
    )
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    for (of, project) in projects {
        parts.entry(of).or_default().projects.push(project);
    }
    let merges: Vec<MergeRow> = sqlx::query_as(
        "SELECT workstream_id, repository_id, branch, method, own_procedure \
         FROM workstreams.merges WHERE workstream_id = ANY($1) ORDER BY position",
    )
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?;
    for row in merges {
        let own = parts.entry(row.workstream_id).or_default();
        own.merges.push(row.into_merge()?);
    }
    let pieces: Vec<PieceRow> = sqlx::query_as(PIECES)
        .bind(ids)
        .fetch_all(&mut *conn)
        .await?;
    for row in pieces {
        let own = parts.entry(row.workstream_id).or_default();
        own.pieces.push(row.into_piece()?);
    }
    let decisions: Vec<DecisionRow> = sqlx::query_as(DECISIONS).bind(ids).fetch_all(conn).await?;
    for row in decisions {
        let own = parts.entry(row.workstream_id).or_default();
        own.decisions.push(row.into());
    }
    Ok(parts)
}
