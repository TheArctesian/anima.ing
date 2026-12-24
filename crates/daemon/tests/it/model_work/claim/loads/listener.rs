//! H181 review evidence (disposable): what the model report of a node says when the port of a server listens but its
//! router does not answer. The test runs the production loads of `anima_daemon::model::load` against the scripted
//! router of the parent module. It models nothing: each assertion is a fact of the code at the review commit. One
//! assertion pins a gap (it says "gap:"), so a correction of that gap must change it. Delete this file when the tests
//! of T4 of `docs/research/hosting/h181-model-evidence.md` land.

use std::collections::BTreeMap;

use anima_daemon::model::load::{Router, Routers};
use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{copy_in, node};

/// A port that listens and answers each request with 503: a process that holds the port of the server, but whose
/// router does not give its list or its counters.
async fn listener_only() -> u16 {
    let app = axum::Router::new().fallback(|| async { StatusCode::SERVICE_UNAVAILABLE });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let port = listener.local_addr().expect("an address").port();
    tokio::spawn(async move { axum::serve(listener, app).await });
    port
}

#[tokio::test]
async fn h181_a_port_that_listens_keeps_a_copy_ready_and_a_server_that_does_not_listen_loses_it() {
    let node = node().await;
    let a = Uuid::now_v7();
    copy_in(node.root.path(), a);
    assert_eq!(node.load(a, None, false).await, Ok(()));
    assert_eq!(node.report().await.0[0]["state"], json!("ready"));

    let port = listener_only().await;
    let silent = Router::new(port, zeroize::Zeroizing::new("key".to_owned())).expect("a client");
    let listening: Routers = BTreeMap::from([(node.server, silent)]);
    node.shared.tick_with(&listening).await;
    node.shared.tick_with(&listening).await;
    let (models, _) = node.report().await;
    assert_eq!(
        models[0]["state"],
        json!("ready"),
        "gap: a router that gives no list and no counters leaves the copy ready in the report"
    );

    node.shared.tick_with(&Routers::new()).await;
    let (models, _) = node.report().await;
    assert_eq!(
        models,
        Vec::<Value>::new(),
        "a server that the supervisor no longer lists as ready loses its copies"
    );
}
