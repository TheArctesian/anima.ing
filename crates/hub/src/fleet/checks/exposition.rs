//! `GET /metrics` in the Prometheus text format 0.0.4 (INT-001, INT-002, D-24).
//! The route does no authentication: the caller mounts it behind the bearer layer with READ scope.

mod cache;
mod labels;
mod link;
mod model;
mod render;
mod snapshot;
#[cfg(test)]
mod tests;

use std::{path::PathBuf, sync::Arc};

use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use sqlx::PgPool;

use crate::clock::Clock;
use cache::Cache;

const CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";
const FAILED: &str = "The metrics cannot be read now.";

#[derive(Clone)]
struct ExpositionState {
    db: PgPool,
    clock: Arc<dyn Clock>,
    cache: Arc<Cache>,
    /// The control socket of the hub link, for the link families (LNK-019); `None` without a link.
    link: Option<Arc<PathBuf>>,
}

/// `GET /metrics`, cached for ten seconds with one detached build at a time (D-24). `link` is
/// the control socket of the hub link, `None` when the hub has none.
pub fn exposition_router(db: PgPool, clock: Arc<dyn Clock>, link: Option<PathBuf>) -> Router {
    Router::new()
        .route("/metrics", get(scrape))
        .with_state(ExpositionState {
            db,
            clock,
            cache: Arc::default(),
            link: link.map(Arc::new),
        })
}

async fn scrape(State(state): State<ExpositionState>) -> Response {
    let now = state.clock.now();
    let (db, link) = (state.db.clone(), state.link.clone());
    let build = move || async move {
        match snapshot::take(&db, now, link.as_deref().map(PathBuf::as_path)).await {
            Ok(snapshot) => Some(render::render(&snapshot)),
            Err(error) => {
                // checks::Error's text is fixed and holds no value (LOG-007).
                tracing::error!(%error, "the metrics exposition cannot be built");
                None
            }
        }
    };
    match state.cache.body(now, build).await {
        Some(body) => ([(header::CONTENT_TYPE, CONTENT_TYPE)], body).into_response(),
        None => (StatusCode::INTERNAL_SERVER_ERROR, FAILED).into_response(),
    }
}
