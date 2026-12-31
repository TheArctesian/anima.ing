//! The only SQL of the tables of the schema `workstreams` (K2, range 1220-1239). Each change
//! locks the row of its workstream first ([`lock`]), so two changes of one workstream never cross.

mod lead;
mod load;
mod pieces;
mod pull_requests;
mod rows;
mod starts;

pub(super) use self::{
    lead::{
        Thing, add_lead_run, ask, binding, forget_run, keep_call, know, know_of_run, known,
        messages, propose_drop, remove_lead_run, summarise, tell_run, thing_of_call,
        workstream_of_run,
    },
    load::{get, led_by, list, workstream_of_decision, workstream_of_piece},
    pieces::{
        Author, add_piece, brief_changed, decide, decision_changed, link_issue, link_thread, order,
        piece_of_request, place, set_standing,
    },
    pull_requests::{finish_merged, link_pull_request, see},
    starts::{
        PieceStart, add_message, add_start, end_start, failed_starts, launches, may_start,
        remove_start, starts, stop_starts, waiting_messages,
    },
};

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::{
    Error,
    model::{Course, Definition, Workstream},
};
use crate::{ids::WorkstreamId, work::projects::MergeMethod};

const fn method_word(method: MergeMethod) -> &'static str {
    match method {
        MergeMethod::Merge => "merge",
        MergeMethod::Squash => "squash",
        MergeMethod::Rebase => "rebase",
    }
}

/// The workstream `id`, whose row stays locked until the transaction ends.
pub(super) async fn lock(
    conn: &mut PgConnection,
    id: WorkstreamId,
) -> Result<Option<Workstream>, Error> {
    lock_row(&mut *conn, id).await?;
    get(conn, id).await
}

/// Locks the row of the workstream `id` until the transaction ends, if there is one.
pub(super) async fn lock_row(conn: impl PgExecutor<'_>, id: WorkstreamId) -> Result<(), Error> {
    sqlx::query("SELECT 1 FROM workstreams.workstreams WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Writes the definition: a new row, or a change of an existing one that adds 1 to its revision.
pub(super) async fn write_definition(
    conn: &mut PgConnection,
    (id, new): (WorkstreamId, bool),
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let statement = if new {
        "INSERT INTO workstreams.workstreams (id, revision, name, state, level, purpose, \
         not_part_of_it, finished_when, open_questions, lead_bot_id, at_once, review, \
         merges_own_checks, reads_everyone, created_at, changed_at) \
         VALUES ($1, 1, $2, 'active', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13)"
    } else {
        "UPDATE workstreams.workstreams SET revision = revision + 1, name = $2, level = $3, \
         purpose = $4, not_part_of_it = $5, finished_when = $6, open_questions = $7, \
         lead_bot_id = $8, at_once = $9, review = $10, merges_own_checks = $11, \
         reads_everyone = $12, changed_at = $13 WHERE id = $1"
    };
    let brief = &definition.brief;
    sqlx::query(statement)
        .bind(id)
        .bind(&definition.name)
        .bind(definition.level.as_str())
        .bind(&brief.purpose)
        .bind(&brief.not_part_of_it)
        .bind(&brief.finished_when)
        .bind(&brief.open_questions)
        .bind(definition.lead)
        .bind(definition.at_once)
        .bind(definition.review)
        .bind(definition.merges_own_checks)
        .bind(definition.reads_everyone)
        .bind(now)
        .execute(&mut *conn)
        .await?;
    write_projects(conn, id, definition).await?;
    write_merges(conn, id, definition).await
}

async fn write_projects(
    conn: &mut PgConnection,
    id: WorkstreamId,
    definition: &Definition,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM workstreams.projects WHERE workstream_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO workstreams.projects (workstream_id, project_id, position) \
         SELECT $1, project, position FROM unnest($2::uuid[]) \
         WITH ORDINALITY AS chosen (project, position)",
    )
    .bind(id)
    .bind(&definition.projects)
    .execute(conn)
    .await?;
    Ok(())
}

async fn write_merges(
    conn: &mut PgConnection,
    id: WorkstreamId,
    definition: &Definition,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM workstreams.merges WHERE workstream_id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    for (position, merge) in (1_i32..).zip(&definition.merges) {
        sqlx::query(
            "INSERT INTO workstreams.merges \
             (workstream_id, repository_id, branch, method, own_procedure, position) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(merge.repository)
        .bind(&merge.branch)
        .bind(method_word(merge.method))
        .bind(merge.own_procedure)
        .bind(position)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Sets whether the workstream goes on, and adds 1 to its revision.
pub(super) async fn set_course(
    conn: impl PgExecutor<'_>,
    id: WorkstreamId,
    course: Course,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE workstreams.workstreams \
         SET state = $2, revision = revision + 1, changed_at = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(course.as_str())
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the workstream with its pieces and decisions. The threads stay.
pub(super) async fn delete(conn: impl PgExecutor<'_>, id: WorkstreamId) -> Result<(), Error> {
    sqlx::query("DELETE FROM workstreams.workstreams WHERE id = $1")
        .bind(Uuid::from(id))
        .execute(conn)
        .await?;
    Ok(())
}
