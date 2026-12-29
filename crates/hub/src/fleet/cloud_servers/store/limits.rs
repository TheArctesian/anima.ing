//! What counts against the limits of an account (CVM-031).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool};

use crate::{
    fleet::cloud_servers::{
        limits::{Limits, Standing},
        model::CloudServer,
    },
    ids::CloudAccountId,
};

/// Only while no amount of the account is in the currency that it has.
pub(in crate::fleet::cloud_servers) async fn set_currency(
    db: &PgPool,
    id: CloudAccountId,
    currency: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.accounts set currency = $2 where id = $1 and (currency = '' or ( \
           monthly_limit is null and not exists (select from cloud_servers.servers \
             where account_id = $1 and monthly is not null)))",
    )
    .bind(id)
    .bind(currency)
    .execute(db)
    .await
    .map(drop)
}

pub(in crate::fleet::cloud_servers) async fn set_limits(
    conn: &mut PgConnection,
    id: CloudAccountId,
    limits: Limits,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.accounts set monthly_limit = $2, most_servers = $3 where id = $1",
    )
    .bind(id)
    .bind(limits.monthly)
    .bind(limits.servers)
    .execute(conn)
    .await
    .map(drop)
}

/// What counts against the limits of the account at `now`: never a server that was imported.
pub(in crate::fleet::cloud_servers) async fn standing(
    db: impl PgExecutor<'_>,
    id: CloudAccountId,
    now: DateTime<Utc>,
) -> Result<Standing, sqlx::Error> {
    sqlx::query_as(
        "select count(*) as servers, count(*) filter (where monthly is null) as unpriced, \
         coalesce(sum(monthly), 0) + (select coalesce(sum(monthly), 0) from cloud_servers.billed \
           where account_id = $1 and until > $2) as monthly \
         from cloud_servers.servers where account_id = $1 and imported_as is null",
    )
    .bind(id)
    .bind(now)
    .fetch_one(db)
    .await
}

/// Counts a deleted server until the end of its billed hour, and forgets those whose hour ended.
pub(in crate::fleet::cloud_servers) async fn keep_billed(
    conn: &mut PgConnection,
    server: &CloudServer,
    (now, until): (DateTime<Utc>, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from cloud_servers.billed where until <= $1")
        .bind(now)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "insert into cloud_servers.billed (server_id, account_id, monthly, until) \
         select $1, $2, $3, $4 where $3 is not null on conflict (server_id) do nothing",
    )
    .bind(server.id)
    .bind(server.account_id)
    .bind(server.monthly)
    .bind(until)
    .execute(conn)
    .await
    .map(drop)
}
