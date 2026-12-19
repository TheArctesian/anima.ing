//! Synthetic source builders. Each enrolled machine claims with the source image recipe through
//! the real work route of a Hub that has an artifact store, as a daemon does.

use std::net::SocketAddr;

use anima_hub::{
    all_routes_with_artifacts,
    fleet::{access::Edge, events::Bus},
    work::artifacts::Store,
};
use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt as _;

use crate::{
    daemon::harness::{Daemons, PERMITTED},
    hub::dependencies,
};

/// Each of `devices` claims once as an x86-64 Linux builder of public source images.
pub(super) async fn announce(pool: &PgPool, daemons: &Daemons, devices: &[&str]) {
    let (clock, bus) = (daemons.clock.clone(), Bus::new(16));
    let edge = Edge::new(pool.clone(), bus.clone(), clock.clone());
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("artifacts"), 6, 1).unwrap();
    let app = all_routes_with_artifacts(dependencies(pool, clock.clone(), bus), edge, Some(store));
    let app = daemons.signers.signing(app, clock);
    let peer: SocketAddr = format!("{PERMITTED}:50000").parse().unwrap();
    for device in devices {
        let token = daemons.token_for(device).await;
        let body = json!({
            "device":device,"switch":"on","types":["build"],"kinds":["container"],"os":"linux",
            "architecture":"x86_64","free":{"slots":1,"memoryBytes":8_u64<<30,
            "diskBytes":64_u64<<30},"holds":[],"unclean":false,"buildRecipes":["source_image_v1"]
        });
        let mut request = Request::post("/work/v1/claim")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(body.to_string()))
            .unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT, "{device}");
    }
}
