//! The only SQL of the schema `model_gateway`.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool};

use super::{connection::Connection, upstream::Upstream};
use crate::ids::{SourceSecretId, UpstreamId};

#[derive(sqlx::FromRow)]
struct Row {
    id: UpstreamId,
    name: String,
    kind: String,
    place: String,
    secret_id: SourceSecretId,
    agreed_at: Option<DateTime<Utc>>,
    connected_at: DateTime<Utc>,
}

impl Row {
    fn connection(self) -> Result<Connection, sqlx::Error> {
        let upstream = Upstream::from_stored(&self.kind, &self.place)
            .map_err(|refusal| sqlx::Error::Decode(Box::new(refusal)))?;
        Ok(Connection {
            id: self.id,
            name: self.name,
            upstream,
            secret: self.secret_id,
            agreed_at: self.agreed_at,
            connected_at: self.connected_at,
        })
    }
}

pub(super) async fn all(db: &PgPool) -> Result<Vec<Connection>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as("SELECT * FROM model_gateway.upstreams ORDER BY name")
        .fetch_all(db)
        .await?;
    rows.into_iter().map(Row::connection).collect()
}

pub(super) async fn named(
    db: impl PgExecutor<'_>,
    name: &str,
) -> Result<Option<Connection>, sqlx::Error> {
    let row: Option<Row> = sqlx::query_as("SELECT * FROM model_gateway.upstreams WHERE name = $1")
        .bind(name)
        .fetch_optional(db)
        .await?;
    row.map(Row::connection).transpose()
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

pub(super) async fn delete(conn: &mut PgConnection, id: UpstreamId) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM model_gateway.upstreams WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(drop)
}
