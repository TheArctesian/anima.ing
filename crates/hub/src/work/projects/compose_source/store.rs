//! The only SQL of `projects.application_sources`.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::model::{Checked, Follow, Held, Source};
use crate::ids::{DeviceId, RepositoryId};

const COLUMNS: &str = "application_id, device_id, repository_id, path, branch, follow, commit_sha, \
     variables, pending_sha, held, checked_at, problem, environment, pull, keep_previous, updated_at";

#[derive(FromRow)]
struct Row {
    application_id: Uuid,
    device_id: DeviceId,
    repository_id: RepositoryId,
    path: String,
    branch: Option<String>,
    follow: String,
    commit_sha: String,
    variables: Vec<String>,
    pending_sha: Option<String>,
    held: Option<String>,
    checked_at: Option<DateTime<Utc>>,
    problem: Option<String>,
    environment: Option<Vec<u8>>,
    pull: bool,
    keep_previous: bool,
    updated_at: DateTime<Utc>,
}

impl From<Row> for Source {
    fn from(row: Row) -> Self {
        Self {
            application: row.application_id,
            device: row.device_id,
            repository: row.repository_id,
            path: row.path,
            branch: row.branch,
            follow: Follow::from_stored(&row.follow),
            commit: row.commit_sha,
            variables: row.variables,
            pending: row.pending_sha,
            held: row.held.as_deref().and_then(Held::from_stored),
            checked_at: row.checked_at,
            problem: row.problem,
            environment: row.environment,
            pull: row.pull,
            keep: row.keep_previous,
            updated_at: row.updated_at,
        }
    }
}

/// The source of `application`, if it has one.
pub(super) async fn one(db: &PgPool, application: Uuid) -> Result<Option<Source>, sqlx::Error> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM projects.application_sources WHERE application_id = $1"
    ))
    .bind(application)
    .fetch_optional(db)
    .await?;
    Ok(row.map(Source::from))
}

/// The current visibility target, without private Compose or environment data.
pub(super) async fn exact_source(
    conn: &mut PgConnection,
    app: Uuid,
    device: DeviceId,
) -> Result<Option<(RepositoryId, String)>, sqlx::Error> {
    sqlx::query_as("SELECT repository_id, path FROM projects.application_sources WHERE application_id = $1 AND device_id = $2")
        .bind(app)
        .bind(device)
        .fetch_optional(conn)
        .await
}

/// At most `most` sources that follow a branch, the longest unchecked first.
pub(super) async fn followed(db: &PgPool, most: i64) -> Result<Vec<Source>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM projects.application_sources WHERE follow <> 'pinned' \
         ORDER BY checked_at NULLS FIRST, application_id LIMIT $1"
    ))
    .bind(most)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(Source::from).collect())
}

/// Writes `source` as the source of its application, at the commit of an apply just queued.
/// `false`, and no change, when the application has a source on a different machine.
pub(super) async fn put(
    conn: &mut PgConnection,
    source: &Source,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let written = sqlx::query(
        "INSERT INTO projects.application_sources (application_id, device_id, repository_id, \
         path, branch, follow, commit_sha, variables, environment, pull, keep_previous, \
         updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         ON CONFLICT (application_id) DO UPDATE SET repository_id = excluded.repository_id, \
         path = excluded.path, branch = excluded.branch, follow = excluded.follow, \
         commit_sha = excluded.commit_sha, variables = excluded.variables, \
         environment = excluded.environment, pull = excluded.pull, \
         keep_previous = excluded.keep_previous, pending_sha = NULL, held = NULL, \
         problem = NULL, checked_at = NULL, updated_at = excluded.updated_at \
         WHERE application_sources.device_id = excluded.device_id",
    )
    .bind(source.application)
    .bind(source.device)
    .bind(source.repository)
    .bind(&source.path)
    .bind(&source.branch)
    .bind(source.follow.as_str())
    .bind(&source.commit)
    .bind(&source.variables)
    .bind(&source.environment)
    .bind(source.pull)
    .bind(source.keep)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(written.rows_affected() == 1)
}

/// Records one check of a followed branch, unless the source moved since it was read.
pub(super) async fn checked(
    db: &PgPool,
    (application, commit): (Uuid, &str),
    found: &Checked,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE projects.application_sources SET pending_sha = $3, held = $4, problem = $5, \
         checked_at = $6 WHERE application_id = $1 AND commit_sha = $2",
    )
    .bind(application)
    .bind(commit)
    .bind(&found.pending)
    .bind(found.held.map(Held::as_str))
    .bind(found.problem)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

/// Moves `source` from its commit to the commit `to` it is about to apply, once: `false` when
/// another check or the operator moved it first. For the hub (`by_hub`), also `false` when the
/// source is no longer AUTO, holds a change, or the operator changed it since it was read.
pub(super) async fn advance(
    db: &PgPool,
    source: &Source,
    (to, variables): (&str, &[String]),
    (now, by_hub): (DateTime<Utc>, bool),
) -> Result<bool, sqlx::Error> {
    let moved = sqlx::query(
        "UPDATE projects.application_sources SET commit_sha = $3, variables = $4, \
         pending_sha = NULL, held = NULL, problem = NULL, checked_at = $5, updated_at = $5 \
         WHERE application_id = $1 AND commit_sha = $2 AND (NOT $6 OR \
         (follow = 'auto' AND held IS NULL AND updated_at = $7))",
    )
    .bind(source.application)
    .bind(&source.commit)
    .bind(to)
    .bind(variables)
    .bind(now)
    .bind(by_hub)
    .bind(source.updated_at)
    .execute(db)
    .await?;
    Ok(moved.rows_affected() == 1)
}

/// Puts back the source that [`advance`] moved to `to` when its apply could not be queued:
/// `to` waits again, with the fixed words `problem`.
pub(super) async fn restore(
    db: &PgPool,
    source: &Source,
    (to, problem): (&str, &'static str),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE projects.application_sources SET commit_sha = $2, variables = $3, \
         pending_sha = $4, held = NULL, problem = $5 WHERE application_id = $1 AND commit_sha = $4",
    )
    .bind(source.application)
    .bind(&source.commit)
    .bind(&source.variables)
    .bind(to)
    .bind(problem)
    .execute(db)
    .await?;
    Ok(())
}

/// Sets the follow mode of a source; PINNED drops what waits. `None` for no source.
pub(super) async fn set_follow(
    conn: &mut PgConnection,
    application: Uuid,
    follow: Follow,
    now: DateTime<Utc>,
) -> Result<Option<Source>, sqlx::Error> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "UPDATE projects.application_sources SET follow = $2, updated_at = $3, \
         pending_sha = CASE WHEN $2 = 'pinned' THEN NULL ELSE pending_sha END, \
         held = CASE WHEN $2 = 'pinned' THEN NULL ELSE held END \
         WHERE application_id = $1 RETURNING {COLUMNS}"
    ))
    .bind(application)
    .bind(follow.as_str())
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(Source::from))
}

/// Forgets the source of an application that was removed from its machine.
pub(super) async fn forget(db: &PgPool, application: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM projects.application_sources WHERE application_id = $1")
        .bind(application)
        .execute(db)
        .await?;
    Ok(())
}
