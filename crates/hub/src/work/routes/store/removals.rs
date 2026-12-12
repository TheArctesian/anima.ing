//! Exact original route and local record presence for the H113 approval fence.

use sqlx::PgConnection;

use crate::ids::RouteId;

use super::{Error, Route, get};

/// The stored route and the presence of its local traffic row for H113.
pub(in crate::work) async fn removal_snapshot(
    conn: &mut PgConnection,
    id: RouteId,
) -> Result<Option<(Route, bool)>, Error> {
    let Some(route) = get(&mut *conn, id).await? else {
        return Ok(None);
    };
    let traffic =
        sqlx::query_scalar("select exists(select 1 from routes.traffic where route_id = $1)")
            .bind(id)
            .fetch_one(conn)
            .await?;
    Ok(Some((route, traffic)))
}

/// Lock the original route before its certificate row. The parent lock also fences insertion.
pub(in crate::work) async fn lock_removal(
    conn: &mut PgConnection,
    id: RouteId,
) -> Result<bool, Error> {
    let route: Option<RouteId> =
        sqlx::query_scalar("select id from routes.route where id = $1 for update")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    if route.is_none() {
        return Ok(false);
    }
    let _: Option<RouteId> =
        sqlx::query_scalar("select route_id from routes.certificate where route_id = $1 for share")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(true)
}
