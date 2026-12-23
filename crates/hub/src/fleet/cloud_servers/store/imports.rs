//! Servers that a person imported (CVM-033).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    fleet::cloud_servers::model::CloudServer,
    ids::{CloudAccountId, CloudServerId},
};

pub(in crate::fleet::cloud_servers) async fn servers_in(
    db: &PgPool,
    account: CloudAccountId,
) -> Result<Vec<CloudServer>, sqlx::Error> {
    sqlx::query_as("select * from cloud_servers.servers where account_id = $1")
        .bind(account)
        .fetch_all(db)
        .await
}

/// The server waits for its install from `now`.
pub(in crate::fleet::cloud_servers) async fn wait_again(
    db: &PgPool,
    id: CloudServerId,
    now: DateTime<Utc>,
) -> Result<CloudServer, sqlx::Error> {
    sqlx::query_as(
        "update cloud_servers.servers set state = 'joining', fault = null, device_id = null, \
         created_at = $2 where id = $1 returning *",
    )
    .bind(id)
    .bind(now)
    .fetch_one(db)
    .await
}
