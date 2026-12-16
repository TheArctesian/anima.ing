use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Request, State},
    response::{IntoResponse, Response},
};
use tokio::net::TcpListener;

use super::*;
use crate::model::magnitude::Budget;

const MODEL: &str = "local:qwen:123";
const INSTANCE: &str = "/api/v1/instances/slot-1";
const STOP: &str = "/api/v1/instances/slot-1/stop";
const CHAT: &str = "/v1/chat/completions";

#[derive(Clone)]
struct Script {
    paths: Arc<Mutex<Vec<String>>>,
    answer: &'static str,
}

async fn reply(State(script): State<Script>, request: Request) -> Response {
    if request
        .headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        != Some("Bearer fixture")
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let path = request.uri().path().to_owned();
    let first = {
        let mut paths = script.paths.lock().unwrap();
        let first = !paths.contains(&path);
        paths.push(path.clone());
        first
    };
    let device = json!({"id":"cuda:1","backend":"cuda"});
    let method = request.method().clone();
    let body = axum::body::to_bytes(request.into_body(), 8192)
        .await
        .unwrap();
    let value = match (method, path.as_str()) {
        (Method::GET, "/api/v1/local-models") => {
            json!({"reconciliationComplete":true,"models":[{"modelId":MODEL}]})
        }
        (Method::POST, "/api/v1/models/local:qwen:123/load-plan") => {
            if first {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({"error":{"code":"prices_pending"}})),
                )
                    .into_response();
            }
            json!({"contextWindowTokens":4096,"device":device,"requiredMemoryBytes":90})
        }
        (Method::POST, "/api/v1/instances") => {
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"modelId":MODEL})
            );
            json!({"id":"slot-1","modelId":MODEL,"lifecycle":{"_tag":"Loading"}})
        }
        (Method::GET, INSTANCE) => {
            json!({"id":"slot-1","modelId":MODEL,"lifecycle":{"_tag":"Ready",
            "device":device,"allocation":{"contextWindowTokens":4096}}})
        }
        (Method::POST, CHAT) => {
            let request = serde_json::from_slice::<Value>(&body).unwrap();
            assert_eq!(request["model"], MODEL);
            if !first {
                assert_eq!(request["messages"][0]["content"], "test");
            }
            json!({"choices":[{"message":{"content":if first {script.answer} else {"ok"}}}]})
        }
        (Method::POST, STOP) => return StatusCode::NO_CONTENT.into_response(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    Json(value).into_response()
}

async fn exercise(gpu: u64, answer: &'static str) -> (Result<Value>, Vec<String>) {
    let script = Script {
        paths: Arc::default(),
        answer,
    };
    let app = Router::new().fallback(reply).with_state(script.clone());
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        axum::serve(socket, app).await.unwrap();
    });
    let owner = tree::identity(i32::try_from(std::process::id()).unwrap()).unwrap();
    let api = Api::new(port, Zeroizing::new("fixture".into()), owner).unwrap();
    let setup = Setup {
        archive: "archive".into(),
        cache: "cache".into(),
        folder: "folder".into(),
        budget: Budget::new(80, gpu, 10).unwrap(),
        prompt: Some("test".into()),
    };
    let result = tokio::time::timeout(Duration::from_secs(15), api.check(&setup))
        .await
        .unwrap();
    server.abort();
    let paths = script.paths.lock().unwrap().clone();
    (result, paths)
}

#[tokio::test]
async fn authenticates_retries_measurement_probes_then_answers_and_stops() {
    let (outcome, paths) = exercise(100, "5").await;
    assert_eq!(outcome.unwrap()["answer"], "ok");
    assert_eq!(&paths[4..], [INSTANCE, CHAT, CHAT, STOP]);
}

#[tokio::test]
async fn rejected_budget_never_starts_a_model() {
    let (outcome, paths) = exercise(99, "5").await;
    assert!(matches!(outcome, Err(Error::Budget)));
    assert!(!paths.iter().any(|path| path.contains("instances")));
}

#[tokio::test]
async fn wrong_answer_stops_instance_without_forwarding_the_prompt() {
    let (outcome, paths) = exercise(100, "6").await;
    assert!(matches!(outcome, Err(Error::Probe)));
    assert_eq!(&paths[4..], [INSTANCE, CHAT, STOP]);
}

#[test]
fn worker_ids_cannot_select_another_path() {
    for wrong in ["", "..", "/", "a?b", "a%2Fb", "#", "https://elsewhere"] {
        assert!(identifier(wrong).is_err());
    }
}

#[test]
fn only_an_explicit_model_refusal_excludes_a_worker() {
    let code = br#"{"error":{"code":"unsupported_model"}}"#;
    let path = "/api/v1/models/local:qwen:123/load-plan";
    assert!(matches!(
        response_error(path, StatusCode::UNPROCESSABLE_ENTITY, code),
        Error::Unsupported
    ));
    assert!(matches!(
        response_error("/api/v1/instances", StatusCode::BAD_REQUEST, code),
        Error::Unsupported
    ));
    for (route, status, bytes) in [
        (path, StatusCode::UNAUTHORIZED, code.as_slice()),
        (path, StatusCode::SERVICE_UNAVAILABLE, code),
        (CHAT, StatusCode::BAD_REQUEST, code),
        (path, StatusCode::BAD_REQUEST, b"unsupported_model"),
    ] {
        assert!(matches!(
            response_error(route, status, bytes),
            Error::Status(_)
        ));
    }
}
