use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use super::row::Row;
use crate::ids::DeviceId;

#[derive(sqlx::FromRow)]
pub(super) struct Confirmation {
    pub program: String,
    pub revision: String,
    pub confirmed_at: DateTime<Utc>,
}

pub(super) async fn confirmations(
    db: impl PgExecutor<'_>,
    device: Option<DeviceId>,
) -> Result<Vec<Confirmation>, sqlx::Error> {
    sqlx::query_as(
        "select program, revision, confirmed_at from agent_threads.terms_confirmations
         where device_id is not distinct from $1",
    )
    .bind(device)
    .fetch_all(db)
    .await
}

/// The name of `device`, locked against its removal.
pub(super) async fn device_name(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("select name from devices.devices where id = $1 for key share")
        .bind(device)
        .fetch_optional(conn)
        .await
}

pub(super) async fn confirm(
    conn: &mut PgConnection,
    device: Option<DeviceId>,
    row: &Row,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into agent_threads.terms_confirmations (device_id, program, revision, confirmed_at)
         values ($1, $2, $3, $4)
         on conflict (device_id, program)
         do update set revision = excluded.revision, confirmed_at = excluded.confirmed_at",
    )
    .bind(device)
    .bind(row.program.word())
    .bind(row.revision())
    .bind(now)
    .execute(conn)
    .await
    .map(drop)
}

pub(super) async fn withdraw(
    conn: &mut PgConnection,
    device: Option<DeviceId>,
    row: &Row,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "delete from agent_threads.terms_confirmations
         where device_id is not distinct from $1 and program = $2",
    )
    .bind(device)
    .bind(row.program.word())
    .execute(conn)
    .await
    .map(drop)
}
