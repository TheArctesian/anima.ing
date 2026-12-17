//! The only SQL of the session references (K2 migration 1084).

use chrono::{DateTime, Utc};
use daemon_core::wire::{SessionReferences, SessionReferencesReceipt};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::model::{Filter, Reference};
use crate::ids::DeviceId;

/// Keeps `list` as the device's whole list when its revision is greater than the stored one,
/// and gives the revision held after. The caller holds the device row lock.
pub(super) async fn record(
    tx: &mut PgConnection,
    device: DeviceId,
    list: &SessionReferences,
) -> Result<SessionReferencesReceipt, sqlx::Error> {
    let (revision, written) = sqlx::query_as::<_, (i64, bool)>(
        "WITH written AS (
            INSERT INTO agent_threads.session_lists AS old (device_id, revision)
            VALUES ($1, $2)
            ON CONFLICT (device_id) DO UPDATE SET revision = EXCLUDED.revision
            WHERE old.revision < EXCLUDED.revision
            RETURNING revision
        )
        SELECT revision, true FROM written
        UNION ALL
        SELECT revision, false FROM agent_threads.session_lists
        WHERE device_id = $1 AND NOT EXISTS (SELECT 1 FROM written)",
    )
    .bind(device)
    .bind(list.revision)
    .fetch_one(&mut *tx)
    .await?;
    if written {
        replace(tx, device, list).await?;
    }
    Ok(SessionReferencesReceipt { revision })
}

/// The rows of `list` replace the device's rows; a session that stays keeps its hub ID. A
/// session that the list leaves out goes, unless it is imported: then it stays as not listed
/// (OD-THR148 A).
async fn replace(
    tx: &mut PgConnection,
    device: DeviceId,
    list: &SessionReferences,
) -> Result<(), sqlx::Error> {
    let rows = &list.sessions;
    let programs: Vec<&str> = rows.iter().map(|row| row.program.as_str()).collect();
    let models: Vec<_> = rows.iter().map(|row| row.local_model.as_deref()).collect();
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let repositories: Vec<Option<&str>> =
        rows.iter().map(|row| row.repository.as_deref()).collect();
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    let started: Vec<DateTime<Utc>> = rows.iter().map(|row| row.started_at).collect();
    let active: Vec<DateTime<Utc>> = rows.iter().map(|row| row.activity_at).collect();
    sqlx::query(
        "DELETE FROM agent_threads.session_references
         WHERE device_id = $1 AND imported_at IS NULL
           AND (program, session_id) NOT IN (SELECT * FROM unnest($2::text[], $3::text[]))",
    )
    .bind(device)
    .bind(&programs)
    .bind(&ids)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE agent_threads.session_references SET listed = false
         WHERE device_id = $1 AND listed
           AND (program, session_id) NOT IN (SELECT * FROM unnest($2::text[], $3::text[]))",
    )
    .bind(device)
    .bind(&programs)
    .bind(&ids)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO agent_threads.session_references AS old
            (id, device_id, program, session_id, repository, title, started_at, activity_at, local_model)
         SELECT gen_random_uuid(), $1, program, session_id, repository, title, started_at, activity_at, local_model
         FROM unnest($2::text[], $3::text[], $4::text[], $5::text[], $6::timestamptz[], $7::timestamptz[], $8::text[])
            AS listed (program, session_id, repository, title, started_at, activity_at, local_model)
         ON CONFLICT (device_id, program, session_id) DO UPDATE SET
            local_model = COALESCE(EXCLUDED.local_model, old.local_model), repository = EXCLUDED.repository, title = EXCLUDED.title,
            started_at = EXCLUDED.started_at, activity_at = EXCLUDED.activity_at, listed = true",
    )
    .bind(device)
    .bind(&programs)
    .bind(&ids)
    .bind(&repositories)
    .bind(&titles)
    .bind(&started)
    .bind(&active)
    .bind(&models)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

pub(super) async fn list(
    pool: &PgPool,
    filter: Filter,
    limit: i64,
) -> Result<Vec<Reference>, sqlx::Error> {
    let (at, id) = filter.after.unzip();
    sqlx::query_as(
        "SELECT id, device_id, program, session_id, repository, title, started_at, activity_at,
                imported_at, listed, local_model
         FROM agent_threads.session_references
         WHERE ($1::uuid IS NULL OR device_id = $1)
           AND ($2::text IS NULL OR program = $2)
           AND ($3::text IS NULL OR repository = $3)
           AND ($4::timestamptz IS NULL OR (activity_at, id) < ($4, $5))
           AND ($7::boolean IS NULL OR (imported_at IS NOT NULL) = $7)
         ORDER BY activity_at DESC, id DESC LIMIT $6",
    )
    .bind(filter.device)
    .bind(filter.program)
    .bind(filter.project)
    .bind(at)
    .bind(id)
    .bind(limit)
    .bind(filter.imported)
    .fetch_all(pool)
    .await
}

pub(super) async fn reference(
    conn: impl sqlx::PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Reference>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device_id, program, session_id, repository, title, started_at, activity_at,
                imported_at, listed, local_model
         FROM agent_threads.session_references WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Locks one reference for a change of its import mark.
async fn locked(tx: &mut PgConnection, id: Uuid) -> Result<Option<Reference>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device_id, program, session_id, repository, title, started_at, activity_at,
                imported_at, listed, local_model
         FROM agent_threads.session_references WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(tx)
    .await
}

/// Marks the reference as imported at `at`, once (OD-THR148 A). Gives the reference and
/// whether this call marked it; `None` for an unknown reference.
pub(super) async fn import(
    tx: &mut PgConnection,
    id: Uuid,
    at: DateTime<Utc>,
) -> Result<Option<(Reference, bool)>, sqlx::Error> {
    let Some(mut reference) = locked(tx, id).await? else {
        return Ok(None);
    };
    if reference.imported_at.is_some() {
        return Ok(Some((reference, false)));
    }
    sqlx::query("UPDATE agent_threads.session_references SET imported_at = $2 WHERE id = $1")
        .bind(id)
        .bind(at)
        .execute(&mut *tx)
        .await?;
    reference.imported_at = Some(at);
    Ok(Some((reference, true)))
}

/// Takes the import mark off; a reference that its node no longer lists goes with it. Gives the
/// reference and whether it was imported; `None` for an unknown reference.
pub(super) async fn forget(
    tx: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(Reference, bool)>, sqlx::Error> {
    let Some(reference) = locked(tx, id).await? else {
        return Ok(None);
    };
    if reference.imported_at.is_none() {
        return Ok(Some((reference, false)));
    }
    let change = if reference.listed {
        "UPDATE agent_threads.session_references SET imported_at = NULL WHERE id = $1"
    } else {
        "DELETE FROM agent_threads.session_references WHERE id = $1"
    };
    sqlx::query(change).bind(id).execute(&mut *tx).await?;
    Ok(Some((reference, true)))
}
