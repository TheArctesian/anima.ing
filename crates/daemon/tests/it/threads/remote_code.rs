//! Synthetic K10 and K8 across the real runner and holder sockets.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_daemon::config::private_file;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use daemon_core::wire::{DaemonToken, Lease};
use serde_json::{Value, json};
use uuid::Uuid;

mod commands;
mod continued;
mod fixture;
mod k8;
mod protected;
use fixture::{fixture, fixture_with_publication};
mod holder;
mod publication;
mod races;
mod whole_tree;

const DEVICE: Uuid = Uuid::from_u128(1);
const LAUNCH: Uuid = Uuid::from_u128(2);
const WORK: Uuid = Uuid::from_u128(3);
const PROJECT: Uuid = Uuid::from_u128(4);
const ACCOUNT: Uuid = Uuid::from_u128(5);
const GRANT: Uuid = Uuid::from_u128(6);
const THREAD: Uuid = Uuid::from_u128(7);
const COMMAND: &str = "../β:prompt";

const CLAUDE: &str = r#"#!/usr/bin/perl
$| = 1;
open(my $started, ">", "started") or die "startup marker"; close($started);
open(my $expected, "<", "supervisor-descriptor") or die "fixture descriptor";
chomp(my $marker = <$expected>);
close($expected);
for my $fd (glob "/proc/$$/fd/*") {
    if ((readlink($fd) // "") eq $marker) {
        open(my $leak, ">", "supervisor-descriptor-leaked") or die "leak marker";
        close($leak);
    }
}
while (my $line = <STDIN>) {
    if ($line =~ /"type":"user"/) {
        open(my $file, ">>", "effects"); print $file "prompt\n"; close($file);
        print qq({"type":"system","subtype":"session_state_changed","state":"idle"}\n);
    }
}
"#;

#[derive(Clone)]
struct Hub(
    Arc<Mutex<Launch>>,
    Option<Arc<races::DispatchGate>>,
    publication::Replies,
    Option<Arc<k8::Renewal>>,
);

#[derive(Debug, PartialEq, Eq)]
enum Claim {
    Available,
    Taken,
}

#[derive(Debug)]
struct Launch {
    claims: Vec<(Value, Value)>,
    folder: PathBuf,
    claim: Claim,
    runner: Option<Uuid>,
    summary: bool,
    summary_attempts: u32,
    done: bool,
    delivered: u32,
    receipts: u32,
    withdrawn: bool,
    refusal: Option<String>,
    lost_refusal: Option<Value>,
    poll_gate: Option<Arc<commands::PollGate>>,
    /// The last control offer, and the stop of the whole tree (WKS-058).
    offer: Option<Value>,
    stop: whole_tree::Stop,
    /// The members that a continue of a session adds to `parameters` (TH209).
    continued: Value,
}

#[tokio::test]
async fn th32_remote_code_claim_spawn_publish_receipt_and_withdrawal() {
    let retry = Arc::new(publication::Retry::default());
    let (kit, home, folder, hub, serving) =
        fixture_with_publication(publication::Replies::Retry(retry.clone())).await;
    retry.ack.restart(&kit).await;
    retry.running.restart(&kit).await;
    wait_for(&hub, |launch| launch.receipts == 2).await;
    assert_eq!(
        std::fs::read_to_string(folder.join("effects")).unwrap(),
        "prompt\n"
    );
    private_file::write(
        home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":false}"#,
    )
    .unwrap();
    wait_for(&hub, |launch| launch.withdrawn).await;
    let observed = hub.0.lock().unwrap();
    assert!(!folder.join("supervisor-descriptor-leaked").exists());
    assert_eq!(observed.delivered, 2);
    assert!(observed.summary_attempts >= 5);
    serving.abort();
}

async fn wait_for(hub: &Hub, reached: impl Fn(&Launch) -> bool) {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if reached(&hub.0.lock().unwrap()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "remote fixture stalled: {:?}; renewal: {:?}",
            hub.0.lock().unwrap(),
            hub.3.as_deref()
        )
    });
}

async fn claim(State(hub): State<Hub>, Json(body): Json<Value>) -> Response {
    let mut state = hub.0.lock().unwrap();
    state
        .claims
        .push((body["free"]["slots"].clone(), body["threadTargets"].clone()));
    if state.claim == Claim::Taken || body["free"]["slots"] != 1 {
        return StatusCode::NO_CONTENT.into_response();
    }
    assert_eq!(body["switch"], "off");
    assert_eq!(body["threads"], "on");
    assert_eq!(body["threadTargets"][0]["project"], PROJECT.to_string());
    state.claim = Claim::Taken;
    let mut parameters = json!({ "launch": LAUNCH, "account": ACCOUNT, "program": "claude_code",
        "folder": state.folder, "access": "ask" });
    if let (Some(all), Some(continued)) = (parameters.as_object_mut(), state.continued.as_object())
    {
        all.extend(continued.clone());
    }
    Json(json!({
        "id": WORK, "type": "agent_thread", "kind": "person", "attempt": 1,
        "lease": lease(),
        "limits": { "seconds": 120, "idleSeconds": 0, "memoryBytes": 0, "diskBytes": 0, "orphanSeconds": 0 },
        "project": PROJECT,
        "parameters": parameters,
    })).into_response()
}

fn lease() -> Lease {
    Lease {
        until: chrono::Utc::now() + chrono::TimeDelta::seconds(90),
    }
}

async fn dispatch(
    State(hub): State<Hub>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    record_dispatch(&hub, &body);
    if let Some(gate) = &hub.1
        && let Some(final_reply) = gate.hold(&headers).await
    {
        return final_reply;
    }
    Json(json!({"authorization": GRANT, "validUntil": chrono::Utc::now(), "remainingMs": 10_000}))
        .into_response()
}

fn record_dispatch(hub: &Hub, body: &Value) {
    let mut state = hub.0.lock().unwrap();
    assert_eq!(state.claim, Claim::Taken);
    assert_eq!(body["device"], DEVICE.to_string());
    assert_eq!(body["launch"], LAUNCH.to_string());
    assert_eq!(body["work"], WORK.to_string());
    assert_eq!(body["attempt"], 1);
    assert!(body.get("account").is_none());
    let runner: Uuid = serde_json::from_value(body["runner"].clone()).unwrap();
    assert!(state.runner.is_none_or(|expected| expected == runner));
    state.runner = Some(runner);
}

async fn report_work(
    State(hub): State<Hub>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    k8::work_report(&hub, &headers, body["state"].as_str());
    publication::before_running_reply(&hub, &body).await;
    let mut state = hub.0.lock().unwrap();
    if body["state"] == "done" {
        assert!(state.summary);
        assert_eq!(body["result"]["thread"], state.runner.unwrap().to_string());
        state.done = true;
        k8::mark(&hub, k8::Phase::DoneReport);
    }
    Json(json!({"lease":lease(), "logEnd":0, "stop":null}))
}

async fn evidence(State(hub): State<Hub>, Json(body): Json<Value>) -> Response {
    let mut state = hub.0.lock().unwrap();
    assert_eq!(body["launch"], LAUNCH.to_string());
    if body["outcome"] == "not_created" {
        assert!(body.get("thread").is_none());
        if state.continued["unattended"] == true {
            if let Some(first) = &state.lost_refusal {
                assert_eq!(first, &body);
            } else {
                state.lost_refusal = Some(body);
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
        }
        let cause = body["cause"].as_str().unwrap();
        state.refusal = Some(cause.to_owned());
        return Json(
            json!({"launch":LAUNCH, "state":cause, "cause":cause, "thread":null,
            "binding":"unbound", "firstCommand":Uuid::from_u128(8)}),
        )
        .into_response();
    }
    assert_eq!(body["thread"], state.runner.unwrap().to_string());
    state.withdrawn |= body["publication"] == "withdrawn";
    Json(
        json!({"launch":LAUNCH, "state":"started", "cause":null, "thread":THREAD,
        "binding":"bound", "firstCommand":Uuid::from_u128(8)}),
    )
    .into_response()
}
