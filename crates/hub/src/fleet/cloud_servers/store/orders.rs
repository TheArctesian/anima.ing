//! Several servers in one order (CVM-034).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool, types::Json};
use uuid::Uuid;

use crate::{
    fleet::cloud_servers::several::Asked,
    ids::{CloudAccountId, CloudServerId},
};

#[derive(Debug, sqlx::FromRow)]
pub(in crate::fleet::cloud_servers) struct OrderRow {
    pub id: Uuid,
    pub account_id: CloudAccountId,
    pub asked: Json<Asked>,
    pub monthly: Option<f64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, sqlx::FromRow)]
pub(in crate::fleet::cloud_servers) struct LineRow {
    pub name: String,
    pub server_id: Option<CloudServerId>,
    pub fault: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
}

pub(in crate::fleet::cloud_servers) async fn order(
    db: &PgPool,
    id: Uuid,
) -> Result<Option<OrderRow>, sqlx::Error> {
    sqlx::query_as("select * from cloud_servers.orders where id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
}

pub(in crate::fleet::cloud_servers) async fn lines(
    db: &PgPool,
    order: Uuid,
) -> Result<Vec<LineRow>, sqlx::Error> {
    sqlx::query_as("select * from cloud_servers.order_lines where order_id = $1 order by place")
        .bind(order)
        .fetch_all(db)
        .await
}

/// Writes the order with a line for each of its names, and forgets the orders of before `oldest`.
/// `false` when the hub has the order already.
pub(in crate::fleet::cloud_servers) async fn add(
    conn: &mut PgConnection,
    order: &OrderRow,
    oldest: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query("delete from cloud_servers.orders where created_at < $1")
        .bind(oldest)
        .execute(&mut *conn)
        .await?;
    let added = sqlx::query(
        "insert into cloud_servers.orders (id, account_id, asked, monthly, created_at) \
         values ($1, $2, $3, $4, $5) on conflict (id) do nothing",
    )
    .bind(order.id)
    .bind(order.account_id)
    .bind(&order.asked)
    .bind(order.monthly)
    .bind(order.created_at)
    .execute(&mut *conn)
    .await?;
    if added.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query(
        "insert into cloud_servers.order_lines (order_id, place, name) \
         select $1, (place - 1)::integer, name from unnest($2::text[]) with ordinality as n (name, place)",
    )
    .bind(order.id)
    .bind(&order.asked.names)
    .execute(conn)
    .await?;
    Ok(true)
}

/// Gives a line the server that was written down for it. `false` when the line has one.
pub(in crate::fleet::cloud_servers) async fn set_server(
    conn: &mut PgConnection,
    (order, name): (Uuid, &str),
    server: CloudServerId,
) -> Result<bool, sqlx::Error> {
    let set = sqlx::query(
        "update cloud_servers.order_lines set server_id = $3, fault = null \
         where order_id = $1 and name = $2 and server_id is null",
    )
    .bind(order)
    .bind(name)
    .bind(server)
    .execute(conn)
    .await?;
    Ok(set.rows_affected() == 1)
}

/// The orders with a server that was not sent, the oldest first.
pub(in crate::fleet::cloud_servers) async fn waiting(
    db: &PgPool,
) -> Result<Vec<OrderRow>, sqlx::Error> {
    sqlx::query_as(
        "select * from cloud_servers.orders o where exists ( \
           select from cloud_servers.order_lines l join cloud_servers.servers s \
             on s.id = l.server_id where l.order_id = o.id and l.sent_at is null) \
         order by created_at, id",
    )
    .fetch_all(db)
    .await
}

/// Marks the server as sent, before it is sent. `false` when nothing may send it: it was sent, it
/// was deleted, or it is of no order.
pub(in crate::fleet::cloud_servers) async fn take(
    db: &PgPool,
    server: CloudServerId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let taken = sqlx::query(
        "update cloud_servers.order_lines set sent_at = $2 \
         where server_id = $1 and sent_at is null",
    )
    .bind(server)
    .bind(now)
    .execute(db)
    .await?;
    Ok(taken.rows_affected() == 1)
}

/// The server was not made: its line says why and can be ordered again.
pub(in crate::fleet::cloud_servers) async fn refuse(
    conn: &mut PgConnection,
    server: CloudServerId,
    fault: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update cloud_servers.order_lines set server_id = null, sent_at = null, fault = $2 \
         where server_id = $1",
    )
    .bind(server)
    .bind(fault)
    .execute(conn)
    .await
    .map(drop)
}
