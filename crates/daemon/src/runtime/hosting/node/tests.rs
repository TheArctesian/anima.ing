//! One poll of an ordinary computer, with a program at a private socket and a hub on loopback.
use std::{os::unix::fs::PermissionsExt as _, path::Path, sync::Arc, time::Duration};

use anima_applications_wire::{Command, Decision, Message, Reply};
use axum::{Json, Router, routing::post};
use chrono::{SecondsFormat, TimeDelta, Utc};
use serde_json::{Value, json};
use tokio::{
    net::{TcpListener, UnixListener, UnixStream},
    sync::mpsc,
};
use uuid::Uuid;

use super::{
    super::frames::{read, write_reply},
    *,
};
use crate::{
    applications::Client,
    config::origin::Origin,
    hub::{HubClient, TIMEOUT},
    token_store::TokenStore,
};

/// A program that takes container actions only.
async fn answer(mut stream: UnixStream) {
    let message: Message = read(&mut stream).await;
    let reply = match message.command {
        Command::Probe => Reply::Paired,
        Command::PublicPorts => Reply::PublicPorts { ports: Vec::new() },
        Command::Item { .. } => {
            write_reply(&mut stream, &Reply::Ready).await;
            assert!(matches!(read(&mut stream).await, Decision::Start));
            Reply::Succeeded
        }
        _ => Reply::Refused {
            cause: "member_unknown".to_owned(),
        },
    };
    write_reply(&mut stream, &reply).await;
}

fn program(socket: &Path) {
    let listener = UnixListener::bind(socket).unwrap();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(answer(stream));
        }
    });
}

/// The form of a time in K10: whole seconds, UTC.
fn lease() -> Value {
    let until = Utc::now() + TimeDelta::seconds(90);
    json!({ "until": until.to_rfc3339_opts(SecondsFormat::Secs, true) })
}

fn work() -> Value {
    json!({
        "id": Uuid::now_v7(), "type": "container_action", "kind": "host", "attempt": 1,
        "lease": lease(), "project": null, "secrets": [],
        "limits": { "seconds": 120, "idleSeconds": 1, "memoryBytes": 1, "diskBytes": 1, "orphanSeconds": 1 },
        "parameters": { "container": "a".repeat(64), "action": "restart" }
    })
}

async fn hub(home: &Home) -> (HubTarget, mpsc::UnboundedReceiver<Value>) {
    let (sent, received) = mpsc::unbounded_channel();
    let reports = sent.clone();
    let router = Router::new()
        .route(
            "/work/v1/claim",
            post(move |Json(body): Json<Value>| async move {
                sent.send(body).unwrap();
                Json(work())
            }),
        )
        .route(
            "/work/v1/report",
            post(move |Json(body): Json<Value>| async move {
                reports.send(body).unwrap();
                Json(json!({ "lease": lease(), "stop": null, "logEnd": 0 }))
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let (origin, device) = (Origin::default_hub(), Uuid::now_v7());
    let target = HubTarget {
        hub: Arc::new(HubClient::new(base.parse().unwrap(), TIMEOUT).unwrap()),
        device,
        origin,
        // Never read or written here: on a Mac it is the login Keychain of the person.
        tokens: TokenStore::open(home),
        keeps_grok: Arc::default(),
    };
    (target, received)
}

/// The daemon refuses a socket in a folder that others can reach.
fn private_folder() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    folder
}

async fn next(events: &mut mpsc::UnboundedReceiver<Value>) -> Value {
    tokio::time::timeout(Duration::from_secs(10), events.recv())
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn h62_an_ordinary_computer_claims_and_runs_container_work() {
    let folder = private_folder();
    let home = Home::at(folder.path().join("daemon"));
    let socket = folder.path().join("control.sock");
    program(&socket);
    let (target, mut events) = hub(&home).await;
    let owner = Owner::of_user(socket).unwrap();
    let client = Client::of(owner, &target.origin, target.device)
        .await
        .unwrap();
    let mut hosting = Hosting::with(client, &home, target.device).unwrap();

    let token = Arc::new(DaemonToken::from_random([19; 32]));
    poll(flags(home.dir()), (&target, token.clone()), &mut hosting).await;
    let claim = next(&mut events).await;
    assert_eq!(claim["os"], std::env::consts::OS);
    assert_eq!(claim["applications"], "on");
    assert_eq!(claim["types"], json!(["container_action"]));
    assert_eq!(claim["kinds"], json!(["host"]));
    assert_eq!(claim["free"]["slots"], 0, "it asks for no job");
    for state in ["preparing", "running"] {
        assert_eq!(next(&mut events).await["state"], state);
    }

    // The end of an action waits in the journal until a tick reports it.
    while hosting.journal.lock().unwrap().pending().next().is_none() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    hosting.tick(&target, &token);
    let finishing = next(&mut events).await;
    assert_eq!(finishing["state"], "finishing");
    let done = next(&mut events).await;
    assert_eq!(done["state"], "done");
    assert_eq!(done["result"]["outcome"], "succeeded");
}
