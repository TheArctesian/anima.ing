//! `model_measure` (K11 Sections 2 and 4, PULL-011): the probe process sends the fixed request with the server key,
//! and only the fixed answer validates a copy.

use std::sync::{Arc, Mutex};

use anima_daemon::model::load::measure::Measure;
use anima_daemon::model::load::probe::measure;
use anima_daemon::model::supervise;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::post;
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::names::Probe;
use daemon_core::model_work::router::probe::ProbeOrder;
use serde_json::{Value, json};
use uuid::Uuid;

type Asked = Arc<Mutex<Vec<(Option<String>, Value)>>>;

/// A server that answers each request with `text`, and keeps the key and the body of each.
async fn server(text: &'static str) -> (u16, Asked) {
    let asked: Asked = Arc::default();
    let app = axum::Router::new()
        .route(
            "/v1/chat/completions",
            post(
                move |State(asked): State<Asked>, headers: HeaderMap, body: String| async move {
                    let key = headers
                        .get("authorization")
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned);
                    let body = serde_json::from_str(&body).unwrap_or_default();
                    asked.lock().expect("the list").push((key, body));
                    axum::Json(json!({ "choices": [{ "message": { "content": text } }] }))
                },
            ),
        )
        .with_state(asked.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let port = listener.local_addr().expect("an address").port();
    tokio::spawn(async move { axum::serve(listener, app).await });
    (port, asked)
}

fn order(port: u16, probe: &str) -> ProbeOrder {
    ProbeOrder {
        port,
        key: "server-key".to_owned(),
        copy: Uuid::nil(),
        probe: probe.to_owned(),
        parent: std::process::id(),
    }
}

fn program() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_BIN_EXE_anima-daemon"))
}

#[tokio::test]
async fn pull_011_the_probe_process_validates_only_the_fixed_answer() {
    let (port, asked) = server("2 + 3 = 5").await;
    assert_eq!(measure(program(), &order(port, "text_short")).await, Ok(()));
    let asked = asked.lock().expect("the list").clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0.as_deref(), Some("Bearer server-key"));
    assert_eq!(
        asked[0].1["model"],
        json!(Uuid::nil()),
        "the copy is the model"
    );
    assert_eq!(
        asked[0].1["messages"][0]["content"],
        "What is 2 + 3? Answer with the number only."
    );

    let (wrong, _) = server("6").await;
    assert_eq!(
        measure(program(), &order(wrong, "text_short")).await,
        Err(Cause::ProbeFailed)
    );
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("a port")
        .local_addr()
        .expect("an address")
        .port();
    assert_eq!(
        measure(program(), &order(closed, "text_short")).await,
        Err(Cause::ProbeFailed),
        "no server"
    );
    assert_eq!(
        measure(program(), &order(port, "vision_short")).await,
        Err(Cause::ProbeFailed),
        "a probe that this version does not send"
    );
}

#[tokio::test]
async fn a_measure_of_a_copy_that_is_not_loaded_is_copy_not_ready() {
    let root = tempfile::tempdir().expect("a folder");
    let loads = anima_daemon::model::load::Shared::open(super::super::kit::folders(root.path()));
    let ask = Measure {
        server: Uuid::now_v7(),
        copy: Uuid::now_v7(),
        probe: Probe::TextShort,
    };
    let servers = supervise::Shared::default();
    assert_eq!(
        loads.measure(&servers, program(), ask).await,
        Err(Cause::CopyNotReady)
    );
    let vision = Measure {
        probe: Probe::VisionShort,
        ..ask
    };
    assert_eq!(
        loads.measure(&servers, program(), vision).await,
        Err(Cause::MemberUnknown)
    );
}
