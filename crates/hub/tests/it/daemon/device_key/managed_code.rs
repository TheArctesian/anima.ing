//! The daemon routes of managed code need the signature of the `confirmed` key of the device
//! (R-811; `contracts/managed-code.md`, section "Device key"): a correct token with no
//! signature, or with the signature of another device, gets no command and no checkpoint.

use anima_hub::{clock::Clock as _, work::artifacts::Store};
use axum::{
    body::Body,
    http::{HeaderValue, Method, Request, StatusCode, header},
};
use daemon_core::device_key::{HEADER, Subject};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{keyless, signature_refused};
use crate::daemon::{
    harness::{DOCKER_HOST, Daemons, PERMITTED, PVE_01},
    signer::Unsigned,
};

const CODE_POLL: &str = "/daemon/v1/code/poll";
const WORKSPACE_POLL: &str = "/daemon/v2/workspaces/poll";
const HANDOFF_POLL: &str = "/daemon/v1/workspace-handoffs/poll";

fn call(method: Method, path: &str, token: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body.to_owned()))
        .unwrap()
}

fn code_poll() -> String {
    json!({ "device": PVE_01, "workspaces": [], "reports": [] }).to_string()
}

fn workspace_poll() -> String {
    json!({ "device": PVE_01, "ready": true, "report": null,
        "capacity": { "storageBytes": 0, "memoryBytes": 0, "cpuMillis": 0, "tasks": 0 } })
    .to_string()
}

/// The hub with a private artifact store, which the hand-off routes need.
async fn with_store(pool: &PgPool) -> (Daemons, tempfile::TempDir) {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("artifacts"), 8192, 1).unwrap();
    (
        Daemons::new(pool).await.with_artifact_storage(store),
        directory,
    )
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_a_managed_code_poll_needs_the_signature_of_the_key_of_its_device(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let token = daemons.token_for(PVE_01).await;
    let other = daemons.token_for(DOCKER_HOST).await;
    let other = daemons.signers.of(&other).unwrap();
    let body = code_poll();

    let mut alone = call(Method::POST, CODE_POLL, &token, &body);
    alone.extensions_mut().insert(Unsigned);
    let alone = daemons.send(alone, PERMITTED).await;
    let mut stolen = call(Method::POST, CODE_POLL, &token, &body);
    let signature = other.header(
        CODE_POLL,
        Subject::Body(body.as_bytes()),
        daemons.clock.now(),
    );
    stolen
        .headers_mut()
        .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
    let stolen = daemons.send(stolen, PERMITTED).await;
    let signed = call(Method::POST, CODE_POLL, &token, &body);
    let signed = daemons.send(signed, PERMITTED).await;

    assert_eq!(alone, signature_refused());
    assert_eq!(stolen, signature_refused());
    assert_eq!(signed.0, StatusCode::OK, "{}", signed.1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_a_device_with_no_confirmed_key_gets_no_command_and_no_checkpoint(pool: PgPool) {
    let (daemons, _directory) = with_store(&pool).await;
    let (token, _) = keyless(&daemons, PVE_01).await;
    let checkpoint = format!(
        "/daemon/v1/workspace-handoffs/{}/checkpoint",
        Uuid::now_v7()
    );

    for (method, path, body) in [
        (Method::POST, CODE_POLL, code_poll()),
        (Method::POST, WORKSPACE_POLL, workspace_poll()),
        (Method::POST, HANDOFF_POLL, "null".to_owned()),
        (Method::GET, checkpoint.as_str(), String::new()),
    ] {
        let answer = daemons
            .send(call(method, path, &token, &body), PERMITTED)
            .await;
        assert_eq!(answer, signature_refused(), "{path}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_the_get_of_a_checkpoint_signs_its_method_and_an_empty_body(pool: PgPool) {
    let (daemons, _directory) = with_store(&pool).await;
    let token = daemons.token_for(PVE_01).await;
    let signer = daemons.signers.of(&token).unwrap();
    let checkpoint = format!(
        "/daemon/v1/workspace-handoffs/{}/checkpoint",
        Uuid::now_v7()
    );

    let mut as_post = call(Method::GET, &checkpoint, &token, "");
    let empty = Subject::Body(&[]);
    let signature = signer.header_for(("POST", &checkpoint), empty, daemons.clock.now());
    as_post
        .headers_mut()
        .insert(HEADER, HeaderValue::from_str(&signature).unwrap());
    let as_post = daemons.send(as_post, PERMITTED).await;
    let as_get = daemons
        .send(call(Method::GET, &checkpoint, &token, ""), PERMITTED)
        .await;

    assert_eq!(as_post, signature_refused());
    // Past the signature: the hub holds no such transfer for the device.
    assert_eq!(as_get.0, StatusCode::CONFLICT, "{}", as_get.1);
}
