//! Requests for cloud models, with a hub that answers with what it got.

use axum::extract::Path;
use axum::response::{Html, IntoResponse as _};
use axum::routing::get;

use super::*;

const CLOUD: &str = "zed/org/Big";

pub(super) fn gateway() -> Router {
    Router::new()
        .route("/gateway/v1/models", get(listed))
        .route("/gateway/v1/{*form}", post(carried))
}

async fn listed(headers: hyper::HeaderMap) -> Json<Value> {
    assert_eq!(headers["authorization"], format!("Bearer {CREDENTIAL}"));
    Json(
        json!({ "object": "list", "data": [{ "id": CLOUD, "object": "model", "created": 3,
        "owned_by": "zed", "forms": ["chat_completions"] }] }),
    )
}

async fn carried(
    Path(form): Path<String>,
    headers: hyper::HeaderMap,
    Json(body): Json<Value>,
) -> axum::response::Response {
    assert_eq!(headers["authorization"], format!("Bearer {CREDENTIAL}"));
    if body["model"] == "old/model" {
        return (StatusCode::NOT_FOUND, Html("No such page")).into_response();
    }
    if body["stream"] == true {
        assert_eq!(body["stream_options"]["include_usage"], true);
        let events = "data: {\"model\":\"org/Big\",\"choices\":[{}]}\n\n\
            data: {\"choices\":[],\"usage\":{\"prompt_tokens\":5}}\n\ndata: [DONE]\n\n";
        return ([(CONTENT_TYPE, "text/event-stream")], events).into_response();
    }
    let header = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let got = json!({ "form": form, "body": body, "version": header("anthropic-version"),
        "beta": header("anthropic-beta"), "key": header("x-api-key") });
    Json(json!({ "model": "org/Big", "got": got })).into_response()
}

async fn ask(local: &LocalChat, path: &str, body: Value) -> (StatusCode, String) {
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let url = format!("http://127.0.0.1:{}{path}", local.port);
    let asked = client
        .post(url)
        .header("x-api-key", ROUTER_KEY)
        .header("anthropic-version", "2023-06-01")
        .header("anthropic-beta", "one,two")
        .body(body.to_string());
    let asked = if body["node"].is_null() {
        asked
    } else {
        asked.header("anima-node", "fixture-device")
    };
    let reply = asked.send().await.unwrap();
    (reply.status(), reply.text().await.unwrap())
}

#[tokio::test]
async fn mgw_007_a_cloud_model_goes_to_the_hub_with_its_name_and_form() {
    let local = local_chat().await;
    for (path, form) in [
        ("/v1/messages?beta=true", "messages"),
        ("/v1/responses", "responses"),
        ("/v1/chat/completions", "chat/completions"),
    ] {
        let body = json!({ "model": CLOUD, "max_tokens": 9 });
        let (status, text) = ask(&local, path, body.clone()).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let wanted = json!({ "model": CLOUD, "got": { "form": form, "body": body,
            "version": "2023-06-01", "beta": "one,two", "key": null } });
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), wanted);
    }
    // No node was asked for, so nothing of this can run on a model of the operator.
    assert_eq!(local.fixture.routes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn mgw_006_the_stream_of_a_cloud_model_hides_counts_that_nobody_asked_for() {
    let local = local_chat().await;
    let body = json!({ "model": CLOUD, "stream": true });
    let (status, text) = ask(&local, "/v1/chat/completions", body).await;
    assert_eq!(status, StatusCode::OK);
    assert!(text.contains(CLOUD) && text.contains("[DONE]"), "{text}");
    assert!(!text.contains("prompt_tokens"), "{text}");
}

#[tokio::test]
async fn mgw_007_the_list_has_the_cloud_models_beside_those_of_the_library() {
    let local = local_chat().await;
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let read = async |path: &str| {
        let url = format!("http://127.0.0.1:{}{path}", local.port);
        let reply = client.get(url).bearer_auth(ROUTER_KEY).send().await;
        serde_json::from_str::<Value>(&reply.unwrap().text().await.unwrap()).unwrap()
    };
    let list = read("/v1/models").await;
    assert_eq!(list["data"][0]["id"], MODEL);
    assert_eq!(list["data"][1]["id"], CLOUD);
    for path in ["/v1/models/zed/org/Big", "/v1/models/zed%2Forg%2FBig"] {
        assert_eq!(read(path).await["owned_by"], "zed");
    }
}

#[tokio::test]
async fn a_request_that_cannot_go_to_a_cloud_model_says_why() {
    let local = local_chat().await;
    for (path, body, code) in [
        // A prompt for one computer does not go to a provider.
        (
            "/v1/messages",
            json!({ "model": CLOUD, "node": true }),
            "no_validated_copy",
        ),
        ("/v1/messages", json!({ "model": "old/model" }), "hub_old"),
        (
            "/v1/responses",
            json!({ "model": MODEL }),
            "endpoint_unsupported",
        ),
        (
            "/v1/responses?beta=true",
            json!({ "model": CLOUD }),
            "endpoint_unknown",
        ),
    ] {
        let (status, text) = ask(&local, path, body).await;
        assert!(
            !status.is_success() && text.contains(code),
            "{code}: {text}"
        );
    }
}
