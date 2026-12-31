//! A stop that ends each thread below the thread of the launch (WKS-058), through the real runner and
//! holder: the child that runs ends, and the child whose start still waits never starts.

use std::{
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use agent_threads::control::RunState;

use super::super::side_chat::tree_messages::{START, answer, idle, rows, until};
use super::*;

pub(super) const STOP: &str = "stop-everything";

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum Stop {
    #[default]
    NotAsked,
    Asked,
    Recorded,
}

/// The stop that the hub gives until the computer answers for it.
pub(super) fn given(state: &Launch) -> Option<Value> {
    (state.stop == Stop::Asked).then(|| {
        json!({"commands":[{
            "id":STOP, "account":ACCOUNT, "device":DEVICE, "launch":LAUNCH, "thread":state.runner,
            "payload":{"kind":"stop_tree"},
        }]})
    })
}

pub(super) async fn control(State(hub): State<Hub>, Json(body): Json<Value>) -> StatusCode {
    hub.0.lock().unwrap().offer = Some(body["offer"].clone());
    StatusCode::NO_CONTENT
}

/// The agent whose credential is `credential` starts a child of `program`; the call waits for it.
fn starts(
    credential: PathBuf,
    program: &'static str,
    folder: &Path,
) -> tokio::task::JoinHandle<Result<Value, String>> {
    let brief =
        json!({"brief": "child brief", "program": program, "place": "folder", "folder": folder});
    tokio::task::spawn_blocking(move || answer(&credential, START, &brief))
}

#[tokio::test]
async fn wks_058_a_stop_of_the_whole_tree_ends_the_children_and_calls_off_a_start() {
    let (kit, _home, folder, hub, serving) = fixture(None).await;
    wait_for(&hub, |launch| launch.receipts == 2).await;
    let mut client = kit.client().await;
    let credential = kit.credential();
    let child = starts(credential.clone(), "claude_code", &folder);
    let child = child.await.unwrap().expect("a child starts");
    let child: Uuid = serde_json::from_value(child["thread"].clone()).unwrap();
    idle(&mut client, child).await;
    // The second child waits for the version of its program.
    let (asked, released) = (
        folder.join("version-asked"),
        folder.join("version-released"),
    );
    let codex = kit.program("codex");
    let script = format!(
        "#!/bin/sh\ntouch '{}'\nwhile [ ! -e '{}' ]; do sleep 0.05; done\necho 'codex-cli 0.174.0'\n",
        asked.display(),
        released.display()
    );
    std::fs::write(&codex, script).unwrap();
    std::fs::set_permissions(&codex, std::fs::Permissions::from_mode(0o755)).unwrap();
    let late = starts(credential, "codex", &folder);
    until("the version is asked", async || asked.exists()).await;

    hub.0.lock().unwrap().stop = Stop::Asked;
    wait_for(&hub, |launch| launch.stop == Stop::Recorded).await;
    std::fs::write(released, "").unwrap();

    assert!(late.await.unwrap().is_err(), "its parent ended");
    until("each program ended", async || {
        rows(&mut client)
            .await
            .iter()
            .all(|row| row.state == RunState::Stopped)
    })
    .await;
    assert_eq!(rows(&mut client).await.len(), 2, "no third thread");
    serving.abort();
}
