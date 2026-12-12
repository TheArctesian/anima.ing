//! The shared version fence for every writer of DNS proof.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{
    Error, Route, Settings,
    proof::{self, Resolver},
    store,
};
use crate::ids::RouteId;

/// Reads the proof of a route once and keeps its new state. One failed read changes nothing;
/// a proven name is lost only after several in a row (SF-234).
///
/// # Errors
/// `NotFound`, `Database` or `Unreadable`.
pub async fn check(
    conn: &mut PgConnection,
    (resolver, settings): (&dyn Resolver, &Settings),
    id: RouteId,
    now: DateTime<Utc>,
) -> Result<Route, Error> {
    let route = store::get(&mut *conn, id).await?.ok_or(Error::NotFound)?;
    let read = proof::read(resolver, &settings.proof, &route.name, &route.token).await;
    keep_proof(conn, &route, read, now).await
}

pub(in crate::work) async fn keep_proof(
    conn: &mut PgConnection,
    route: &Route,
    read: proof::Read,
    now: DateTime<Utc>,
) -> Result<Route, Error> {
    let (state, failed) = proof::after(route.proof, route.failed_reads, read);
    store::set_proof(conn, route, (state, failed), now).await?;
    store::get(conn, route.id)
        .await?
        .ok_or(Error::ProofSuperseded)
}
