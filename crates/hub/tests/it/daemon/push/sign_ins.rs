//! The copy of a sign-in from a node (TH205, THR-264, K8 Section 14): the long request, the copy
//! that passes through the hub sealed, the report of the sign-in states, and who may ask.

mod copy;
mod reports;
mod tokens;

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use base64::Engine as _;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use crate::daemon::harness::{Daemons, PERMITTED, PVE_01};

/// Text that only the login file holds; no table, log line or answer may hold it.
const SECRET: &str = "SECRET-refresh-token-9c4d";

const COPY: &str = "mutation($program: AgentThreadLaunchProgram!, $device: ID!) { \
    copyAgentSignInToHub(program: $program, device: $device) { program deviceId copiedAt } }";
const SOURCES: &str = "query($program: AgentThreadLaunchProgram) { \
    agentSignInSources(program: $program) { deviceId program state copy reportedAt } }";

async fn daemon_post(
    daemons: &Daemons,
    path: &str,
    token: &str,
    body: &Value,
) -> (StatusCode, String) {
    let request = Request::post(path)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    daemons.send(request, PERMITTED).await
}

/// The login file of a program: one JSON object that holds [`SECRET`].
fn login_file() -> Vec<u8> {
    json!({ "tokens": { "refresh_token": SECRET } })
        .to_string()
        .into_bytes()
}

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The node's long request, from now on, with `token`.
fn held(daemons: &Daemons, token: &str, device: &'static str) -> JoinHandle<(StatusCode, String)> {
    let (node, token) = (daemons.clone(), token.to_owned());
    tokio::spawn(async move {
        daemon_post(
            &node,
            "/daemon/v1/sign-ins/requests",
            &token,
            &json!({ "device": device }),
        )
        .await
    })
}

/// `copyAgentSignInToHub` with `token`, from now on.
fn asked(daemons: &Daemons, token: &str, program: &str, device: &str) -> JoinHandle<Value> {
    let (person, token) = (daemons.clone(), token.to_owned());
    let variables = json!({ "program": program, "device": device });
    tokio::spawn(async move { person.graphql(Some(&token), COPY, variables).await })
}

/// The one request that the long request of a node got.
async fn request_of(poll: JoinHandle<(StatusCode, String)>) -> Value {
    let (status, body) = poll.await.unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    let requests: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(requests["requests"].as_array().unwrap().len(), 1, "{body}");
    requests["requests"][0].clone()
}

/// The body of a copy of `request` from `device`.
fn copy_body(device: &str, request: &Value, state: &str, sign_in: Option<&[u8]>) -> Value {
    let mut body = json!({
        "device": device,
        "request": request["request"],
        "program": request["program"],
        "state": state,
    });
    if let Some(bytes) = sign_in {
        body["signIn"] = json!(base64(bytes));
    }
    body
}

async fn send_copy(daemons: &Daemons, token: &str, body: &Value) -> (StatusCode, String) {
    daemon_post(daemons, "/daemon/v1/sign-ins/copy", token, body).await
}

/// The hub asks the node `PVE_01` for `program` and the node sends `state` (with the login file
/// for `sent`); the answer of the mutation.
async fn copied_with(daemons: &Daemons, token: &str, program: &str, state: &str) -> Value {
    let poll = held(daemons, token, PVE_01);
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mutation = asked(daemons, &daemons.operator, program, PVE_01);
    let request = request_of(poll).await;
    let file = login_file();
    let sign_in = (state == "sent").then_some(file.as_slice());
    let sent = send_copy(daemons, token, &copy_body(PVE_01, &request, state, sign_in)).await;
    assert_eq!(sent.0, StatusCode::NO_CONTENT, "{}", sent.1);
    mutation.await.unwrap()
}

fn code(answer: &Value) -> &str {
    answer["errors"][0]["extensions"]["code"]
        .as_str()
        .unwrap_or_default()
}

fn message(answer: &Value) -> &str {
    answer["errors"][0]["message"].as_str().unwrap_or_default()
}
