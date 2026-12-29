//! The hub mounts every session tunnel (K4 Sections 2, 8.1 and 9).

use std::{net::SocketAddr, sync::Arc};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::events::Bus,
    tunnels,
};
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt as _;
use sqlx::PgPool;
use tower::ServiceExt as _;

use super::{harness::CLIENT_ADDR, now};

async fn open_at(app: &Router, path: &str, peer: &str, token: &str) -> (StatusCode, String) {
    let mut request = Request::get(format!("{path}?token={token}"))
        .body(Body::empty())
        .unwrap();
    let peer: SocketAddr = format!("{peer}:50000").parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn k4_2_the_session_tunnels_serve_the_terminal_guacamole_and_files_tunnels(pool: PgPool) {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now()));
    let app = tunnels(&crate::hub::dependencies(&pool, clock, Bus::new(16)));
    for path in ["/terminal", "/tunnel", "/files"] {
        let (status, body) = open_at(&app, path, CLIENT_ADDR, "unknown").await;
        // Each route's own refusal of an unknown ticket, not a missing route's 404.
        assert_eq!(
            (status, body.as_str()),
            (StatusCode::FORBIDDEN, ""),
            "{path}"
        );
    }
}
