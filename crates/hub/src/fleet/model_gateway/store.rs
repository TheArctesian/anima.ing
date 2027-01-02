//! The only SQL of the schema `model_gateway`.

use sqlx::{FromRow, PgConnection, PgExecutor, PgPool, Row as _, postgres::PgRow};

use super::{connection::Connection, upstream::Upstream};
use crate::ids::UpstreamId;

impl FromRow<'_, PgRow> for Connection {
    fn from_row(row: &PgRow) -> Result<Self, sqlx::Error> {
        let upstream = Upstream::from_stored(row.try_get("kind")?, row.try_get("place")?)
            .map_err(|refusal| sqlx::Error::Decode(Box::new(refusal)))?;
        Ok(Self {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            upstream,
            secret: row.try_get("secret_id")?,
            agreed_at: row.try_get("agreed_at")?,
            connected_at: row.try_get("connected_at")?,
            models: row.try_get("models")?,
        })
    }
}

pub(super) async fn all(db: &PgPool) -> Result<Vec<Connection>, sqlx::Error> {
    sqlx::query_as("SELECT * FROM model_gateway.upstreams ORDER BY name")
        .fetch_all(db)
        .await
}

pub(super) async fn named(
    db: impl PgExecutor<'_>,
    name: &str,
) -> Result<Option<Connection>, sqlx::Error> {
    sqlx::query_as("SELECT * FROM model_gateway.upstreams WHERE name = $1")
        .bind(name)
        .fetch_optional(db)
        .await
}

pub(super) async fn insert(
    conn: &mut PgConnection,
    connection: &Connection,
) -> Result<(), sqlx::Error> {
    let (kind, place) = connection.upstream.stored();
    sqlx::query(
        "INSERT INTO model_gateway.upstreams \
         (id, name, kind, place, secret_id, agreed_at, connected_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(connection.id)
    .bind(&connection.name)
    .bind(kind)
    .bind(place)
    .bind(connection.secret)
    .bind(connection.agreed_at)
    .bind(connection.connected_at)
    .execute(conn)
    .await
    .map(drop)
}

/// Whether the upstream is still there.
pub(super) async fn offer(
    conn: &mut PgConnection,
    id: UpstreamId,
    models: &[String],
) -> Result<bool, sqlx::Error> {
    sqlx::query("UPDATE model_gateway.upstreams SET models = $2 WHERE id = $1")
        .bind(id)
        .bind(models)
        .execute(conn)
        .await
        .map(|done| done.rows_affected() == 1)
}

/// Whether this call removed it.
pub(super) async fn delete(conn: &mut PgConnection, id: UpstreamId) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM model_gateway.upstreams WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(|done| done.rows_affected() == 1)
}
