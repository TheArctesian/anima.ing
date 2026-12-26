//! Servers that a person imported (CVM-033).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    fleet::cloud_servers::{model::CloudServer, providers::Provider},
    ids::{CloudAccountId, CloudServerId, DeviceId},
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

/// Each device that is a server in the list, with the ID of the server when it is at `provider`.
pub(in crate::fleet::cloud_servers) async fn servers_with_device(
    db: &PgPool,
    provider: Provider,
) -> Result<Vec<(Option<String>, DeviceId)>, sqlx::Error> {
    sqlx::query_as(
        "select case when a.provider = $1 then s.provider_id end, s.device_id \
         from cloud_servers.servers s join cloud_servers.accounts a on a.id = s.account_id \
         where s.device_id is not null",
    )
    .bind(provider.key())
    .fetch_all(db)
    .await
}

/// The server waits from `now` for a person to install Anima on it.
pub(in crate::fleet::cloud_servers) async fn wait_again(
    db: &PgPool,
    id: CloudServerId,
    now: DateTime<Utc>,
) -> Result<CloudServer, sqlx::Error> {
    sqlx::query_as(
        "update cloud_servers.servers set state = 'joining', fault = null, device_id = null, \
         waits_since = $2 where id = $1 returning *",
    )
    .bind(id)
    .bind(now)
    .fetch_one(db)
    .await
}
