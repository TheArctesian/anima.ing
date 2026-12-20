//! The only SQL of the schema `containers` (K2 1160, CQ-032): the skipped updates of HOST-056.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use super::skips::{Skip, SkipKind, Target};
use crate::ids::DeviceId;

type Row = (
    DeviceId,
    String,
    String,
    String,
    Option<String>,
    DateTime<Utc>,
);

fn skip_of((device, kind, subject, skipped, revision, skipped_at): Row) -> Option<Skip> {
    Some(Skip {
        device,
        kind: SkipKind::stored(&kind)?,
        subject,
        skipped,
        revision,
        skipped_at,
    })
}

/// The skips of a device, by kind and subject. A row of a kind that this hub does not know is
/// left out.
pub(super) async fn skips(db: &PgPool, device: DeviceId) -> Result<Vec<Skip>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "select device_id, kind, subject, skipped, revision, skipped_at \
         from containers.update_skips where device_id = $1 order by kind, subject",
    )
    .bind(device)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().filter_map(skip_of).collect())
}

/// Writes the skip in place of an earlier skip of its target.
pub(super) async fn put(conn: &mut PgConnection, skip: &Skip) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into containers.update_skips \
         (device_id, kind, subject, skipped, revision, skipped_at) values ($1, $2, $3, $4, $5, $6) \
         on conflict (device_id, kind, subject) do update set skipped = excluded.skipped, \
         revision = excluded.revision, skipped_at = excluded.skipped_at",
    )
    .bind(skip.device)
    .bind(skip.kind.as_str())
    .bind(&skip.subject)
    .bind(&skip.skipped)
    .bind(&skip.revision)
    .bind(skip.skipped_at)
    .execute(conn)
    .await
    .map(drop)
}

/// Removes the skip of the target, and gives it; `None` when there was none.
pub(super) async fn remove(
    conn: &mut PgConnection,
    target: &Target,
) -> Result<Option<Skip>, sqlx::Error> {
    let row: Option<Row> = sqlx::query_as(
        "delete from containers.update_skips where device_id = $1 and kind = $2 and subject = $3 \
         returning device_id, kind, subject, skipped, revision, skipped_at",
    )
    .bind(target.device)
    .bind(target.kind.as_str())
    .bind(&target.subject)
    .fetch_optional(conn)
    .await?;
    Ok(row.and_then(skip_of))
}

/// Removes each skip that ended, only while it still skips the same value, so that a skip
/// written since stays.
pub(super) async fn forget(db: &PgPool, ended: &[Skip]) -> Result<(), sqlx::Error> {
    for skip in ended {
        sqlx::query(
            "delete from containers.update_skips \
             where device_id = $1 and kind = $2 and subject = $3 and skipped = $4 \
             and revision is not distinct from $5",
        )
        .bind(skip.device)
        .bind(skip.kind.as_str())
        .bind(&skip.subject)
        .bind(&skip.skipped)
        .bind(&skip.revision)
        .execute(db)
        .await?;
    }
    Ok(())
}
