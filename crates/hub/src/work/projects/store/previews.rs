//! The hub's copy of the custom social preview of a repository (PRO-074; table
//! `projects.repository_previews`). The address it came from is never stored.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use crate::ids::RepositoryId;

/// What a list shows of a stored copy: its type and its size, not its bytes.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::work::projects) struct PreviewSize {
    pub repository_id: RepositoryId,
    pub media_type: String,
    pub byte_size: i32,
}

/// Stores the copy of `repository`; compares before it writes, so the same image again changes
/// nothing (SRC-012). Returns whether a row was written.
pub(in crate::work::projects) async fn put(
    conn: &mut PgConnection,
    repository: RepositoryId,
    (media_type, bytes, sha256): (&str, &[u8], &[u8]),
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let written = sqlx::query(
        "INSERT INTO projects.repository_previews (repository_id, media_type, bytes, sha256, fetched_at)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (repository_id) DO UPDATE
         SET media_type = excluded.media_type, bytes = excluded.bytes,
             sha256 = excluded.sha256, fetched_at = excluded.fetched_at
         WHERE (projects.repository_previews.media_type, projects.repository_previews.sha256)
               IS DISTINCT FROM (excluded.media_type, excluded.sha256)",
    )
    .bind(repository)
    .bind(media_type)
    .bind(bytes)
    .bind(sha256)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(written.rows_affected() > 0)
}

/// Deletes the copy of `repository`; returns whether there was one.
pub(in crate::work::projects) async fn remove(
    conn: &mut PgConnection,
    repository: RepositoryId,
) -> Result<bool, sqlx::Error> {
    let removed = sqlx::query("DELETE FROM projects.repository_previews WHERE repository_id = $1")
        .bind(repository)
        .execute(conn)
        .await?;
    Ok(removed.rows_affected() > 0)
}

/// Deletes the copies of `repositories`.
pub(in crate::work::projects) async fn remove_each(
    conn: &mut PgConnection,
    repositories: &[RepositoryId],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM projects.repository_previews WHERE repository_id = ANY($1)")
        .bind(repositories)
        .execute(conn)
        .await
        .map(drop)
}

/// The type and the size of the copies of `repositories`, in one query and with no bytes read.
pub(in crate::work::projects) async fn sizes(
    db: &PgPool,
    repositories: &[RepositoryId],
) -> Result<Vec<PreviewSize>, sqlx::Error> {
    sqlx::query_as(
        "SELECT repository_id, media_type, octet_length(bytes) AS byte_size \
         FROM projects.repository_previews WHERE repository_id = ANY($1)",
    )
    .bind(repositories)
    .fetch_all(db)
    .await
}

/// The bytes of the copy of `repository`, read only when a client selects them.
pub(in crate::work::projects) async fn bytes_of(
    db: &PgPool,
    repository: RepositoryId,
) -> Result<Option<Vec<u8>>, sqlx::Error> {
    sqlx::query_scalar("SELECT bytes FROM projects.repository_previews WHERE repository_id = $1")
        .bind(repository)
        .fetch_optional(db)
        .await
}
