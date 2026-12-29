//! The web client as the hub's fallback (D-2, K7): logged without its path.

use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};

use anima_hub::{
    clock::{Clock, SystemClock},
    fleet::{
        access::PublicOrigin,
        events::{Bus, process_log},
    },
    router,
    schema::build_schema,
    web_fallback,
};
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tempfile::TempDir;
use tower::ServiceExt as _;

use crate::hub::dependencies;

const INDEX_HTML: &str = "<!doctype html><script>start()</script>";
const MARKER: &str = "SECRET-PATH-MARKER";

fn web_root() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), INDEX_HTML).unwrap();
    dir
}

fn origin() -> PublicOrigin {
    PublicOrigin::new("https://hub.anima.ing".to_owned())
}

fn hub(pool: &PgPool, root: &Path) -> Router {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let schema = build_schema(dependencies(pool, clock.clone(), Bus::new(1)));
    router(schema, pool.clone(), clock).merge(web_fallback(Some(root), &origin()))
}

fn no_database() -> PgPool {
    PgPoolOptions::new()
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap()
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let response = app.clone().oneshot(request).await.unwrap();
    let (status, headers) = (response.status(), response.headers().clone());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

/// Also the contract of the liveness probe itself: no token, no database (R-026).
#[tokio::test]
async fn d_2_health_still_answers_ok_with_a_web_root() {
    let root = web_root();
    let app = hub(&no_database(), root.path());
    let (status, headers, body) = send(&app, get("/health")).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "ok"));
    assert!(headers.get(header::CONTENT_SECURITY_POLICY).is_none());
}

#[tokio::test]
async fn d_2_post_graphql_still_reaches_graphql_with_a_web_root() {
    let root = web_root();
    let app = hub(&no_database(), root.path());
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "query": "{ nosuch }" }).to_string()))
        .unwrap();
    let (status, headers, body) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    let content_type = headers[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.contains("json"), "{content_type}");
    assert!(headers.get(header::CONTENT_SECURITY_POLICY).is_none());
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert!(answer["errors"].is_array(), "{answer}");
}

#[tokio::test]
async fn d_2_explicit_routes_keep_their_method_answers_with_a_web_root() {
    let root = web_root();
    let app = hub(&no_database(), root.path());
    assert_eq!(
        send(&app, get("/graphql")).await.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
    let post = Request::post("/health").body(Body::empty()).unwrap();
    assert_eq!(send(&app, post).await.0, StatusCode::METHOD_NOT_ALLOWED);
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn log_007_a_web_client_request_is_logged_without_its_path() {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    // A second dispatcher keeps other test threads from caching these callsites as disabled.
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();

    let root = web_root();
    let app = hub(&no_database(), root.path());
    for path in [format!("/{MARKER}"), format!("/_app/{MARKER}.js?{MARKER}")] {
        send(&app, get(&path)).await;
    }

    let log = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("[no route]"), "{log}");
    assert_eq!(log.matches("request served").count(), 2, "{log}");
    assert!(!log.contains(MARKER), "{log}");
}
