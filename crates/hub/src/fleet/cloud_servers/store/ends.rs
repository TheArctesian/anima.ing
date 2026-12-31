//! When the hub deletes a server by itself (CVM-032).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use crate::{
    fleet::cloud_servers::{ending::Ending, model::CloudServer},
    ids::CloudServerId,
};

/// The server with its new end, or `None` when there is no such server.
pub(in crate::fleet::cloud_servers) async fn set_end(
    conn: &mut PgConnection,
    id: CloudServerId,
    ending: Ending,
    now: DateTime<Utc>,
) -> Result<Option<CloudServer>, sqlx::Error> {
    sqlx::query_as(
        "update cloud_servers.servers set delete_at = $2, idle_minutes = $3, end_set_at = $4, \
         end_fault = null, end_tried_at = null where id = $1 returning *",
    )
    .bind(id)
    .bind(ending.delete_at(now))
    .bind(ending.idle_minutes)
    .bind(ending.set_at(now))
    .fetch_optional(conn)
    .await
}

pub(in crate::fleet::cloud_servers) async fn with_end(
    db: &PgPool,
) -> Result<Vec<CloudServer>, sqlx::Error> {
    sqlx::query_as(
        "select * from cloud_servers.servers \
         where delete_at is not null or idle_minutes is not null order by created_at",
    )
    .fetch_all(db)
    .await
}

pub(in crate::fleet::cloud_servers) async fn set_end_fault(
    conn: &mut PgConnection,
    id: CloudServerId,
    fault: &str,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("update cloud_servers.servers set end_fault = $2, end_tried_at = $3 where id = $1")
        .bind(id)
        .bind(fault)
        .bind(now)
        .execute(conn)
        .await
        .map(drop)
}
