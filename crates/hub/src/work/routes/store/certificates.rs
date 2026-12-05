//! The SQL of the certificates of the routes: the failed orders, the stored certificate with its
//! sealed key and the threshold of its warning already announced (Section 12.5, task H22).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use crate::{ids::RouteId, work::routes::Error};

/// The failed orders in a row of a route and when it may ask again.
pub(in crate::work::routes) async fn issue_state(
    db: impl PgExecutor<'_>,
    id: RouteId,
) -> Result<(u32, Option<DateTime<Utc>>), Error> {
    let (failures, next): (i32, Option<DateTime<Utc>>) =
        sqlx::query_as("SELECT issue_failures, next_issue_at FROM routes.route WHERE id = $1")
            .bind(id)
            .fetch_one(db)
            .await?;
    Ok((u32::try_from(failures).unwrap_or(0), next))
}

/// Records a failed order.
pub(in crate::work::routes) async fn issue_failed(
    db: impl PgExecutor<'_>,
    id: RouteId,
    failures: u32,
    next: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query("UPDATE routes.route SET issue_failures = $2, next_issue_at = $3 WHERE id = $1")
        .bind(id)
        .bind(i32::try_from(failures).unwrap_or(i32::MAX))
        .bind(next)
        .execute(db)
        .await?;
    Ok(())
}

/// A certificate with its sealed key, as stored.
pub(in crate::work::routes) struct StoredCertificate {
    pub chain_pem: String,
    pub sealed_key: Vec<u8>,
    pub not_after: DateTime<Utc>,
}

/// Replaces the certificate of a route and clears its failed orders.
pub(in crate::work::routes) async fn store_certificate(
    conn: &mut PgConnection,
    id: RouteId,
    certificate: &StoredCertificate,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO routes.certificate (route_id, chain_pem, sealed_key, not_after, stored_at) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (route_id) DO UPDATE SET chain_pem = $2, sealed_key = $3, not_after = $4, \
                                              stored_at = $5, warned_days = NULL",
    )
    .bind(id)
    .bind(&certificate.chain_pem)
    .bind(&certificate.sealed_key)
    .bind(certificate.not_after)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE routes.route SET issue_failures = 0, next_issue_at = NULL WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The certificate of a route with its sealed key.
pub(in crate::work::routes) async fn certificate(
    db: impl PgExecutor<'_>,
    id: RouteId,
) -> Result<Option<StoredCertificate>, Error> {
    let row: Option<(String, Vec<u8>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT chain_pem, sealed_key, not_after FROM routes.certificate WHERE route_id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;
    Ok(
        row.map(|(chain_pem, sealed_key, not_after)| StoredCertificate {
            chain_pem,
            sealed_key,
            not_after,
        }),
    )
}

/// The routes that have a certificate.
pub(in crate::work::routes) async fn with_certificate(
    db: impl PgExecutor<'_>,
) -> Result<Vec<RouteId>, Error> {
    Ok(
        sqlx::query_scalar("SELECT route_id FROM routes.certificate ORDER BY route_id")
            .fetch_all(db)
            .await?,
    )
}

/// The name of a route, the end of its certificate and the threshold already announced, with
/// the row locked until the caller's transaction ends.
pub(in crate::work::routes) async fn lock_warning(
    conn: &mut PgConnection,
    id: RouteId,
) -> Result<Option<(String, DateTime<Utc>, Option<u16>)>, Error> {
    let row: Option<(String, DateTime<Utc>, Option<i16>)> = sqlx::query_as(
        "SELECT r.name, c.not_after, c.warned_days FROM routes.certificate c \
         JOIN routes.route r ON r.id = c.route_id WHERE c.route_id = $1 FOR UPDATE OF c",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(|(name, not_after, warned)| {
        let warned = warned.map(u16::try_from).transpose();
        warned
            .map(|warned| (name, not_after, warned))
            .map_err(|_| Error::Unreadable)
    })
    .transpose()
}

/// Keeps `days` as the threshold announced for the certificate of a route.
pub(in crate::work::routes) async fn set_warned(
    conn: &mut PgConnection,
    id: RouteId,
    days: u16,
) -> Result<(), Error> {
    sqlx::query("UPDATE routes.certificate SET warned_days = $2 WHERE route_id = $1")
        .bind(id)
        .bind(i16::try_from(days).unwrap_or(i16::MAX))
        .execute(conn)
        .await?;
    Ok(())
}
