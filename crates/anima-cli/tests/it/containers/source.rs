//! `anima containers apply` from a repository, its source, follow and apply-pending, and
//! `anima_application_source` (HOST-039, R-760, CMD-030).

mod applied;
mod tracking;

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

use super::{DEVICE, TOKEN};

const APPLICATION: &str = "0190a000-0000-7000-8009-000000000001";
const REPOSITORY: &str = "0190a000-0000-7000-8005-000000000001";
const APPLIED: &str = "1111111111111111111111111111111111111111";
const WAITING: &str = "2222222222222222222222222222222222222222";

fn request() -> Value {
    json!({ "id": "0190a000-0000-7000-8008-000000000001", "applicationId": APPLICATION,
            "deviceId": DEVICE, "state": "QUEUED", "reason": null, "health": null })
}

fn source(follow: &str) -> Value {
    json!({ "applicationId": APPLICATION, "repository": REPOSITORY, "path": "deploy/compose.yaml",
            "branch": "main", "commit": APPLIED, "follow": follow, "pending": WAITING,
            "held": "NEW_VARIABLE", "checkedAt": "2026-12-04T10:00:00+00:00", "problem": null })
}

async fn anima(hub: &FakeHub, args: &[&str]) -> crate::kit::Outcome {
    let mut all = args.to_vec();
    all.extend(["--hub", &hub.origin]);
    Anima::new().with("ANIMA_TOKEN", TOKEN).run(&all).await
}

#[tokio::test]
async fn host_039_an_apply_from_a_repository_sends_the_path_and_the_ref_and_warns_before_auto() {
    let hub = FakeHub::start().await;
    hub.answer(
        "QueueApplicationApplyFromRepository",
        data(json!({ "queueApplicationApplyFromRepository": request() })),
    );
    let run = anima(
        &hub,
        &[
            "containers",
            "apply",
            DEVICE,
            "deploy/compose.yaml",
            "--from",
            REPOSITORY,
            "--ref",
            "main",
            "--follow",
            "auto",
        ],
    )
    .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("QUEUED"), "{}", run.stdout);
    assert!(
        run.stderr.contains("controls what this machine runs"),
        "{}",
        run.stderr
    );
    let sent = hub.seen().pop().expect("an apply");
    let input = &sent.variables["input"];
    assert_eq!(input["deviceId"], DEVICE);
    assert_eq!(input["repository"], REPOSITORY);
    assert_eq!(input["path"], "deploy/compose.yaml");
    assert_eq!(input["ref"], "main");
    assert_eq!(input["follow"], "AUTO");
    assert_eq!(input["environmentFile"], Value::Null);
}

#[tokio::test]
async fn host_039_an_apply_from_a_repository_needs_a_ref_and_sends_nothing_without_one() {
    let hub = FakeHub::start().await;
    let run = anima(
        &hub,
        &[
            "containers",
            "apply",
            DEVICE,
            "compose.yaml",
            "--from",
            REPOSITORY,
        ],
    )
    .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("--ref"), "{}", run.stderr);
    assert!(hub.seen().is_empty());
}

#[tokio::test]
async fn host_039_source_shows_the_waiting_commit_and_follow_and_apply_pending_name_the_application()
 {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationSourceRead",
        data(json!({ "applicationSource": source("REVIEW") })),
    );
    hub.answer(
        "SetApplicationFollow",
        data(json!({ "setApplicationFollow": source("PINNED") })),
    );
    hub.answer(
        "ApplyPendingSource",
        data(json!({ "applyPendingSource": request() })),
    );
    let shown = anima(&hub, &["containers", "apply-source", APPLICATION]).await;
    assert_eq!(shown.code, 0, "{shown:?}");
    assert!(
        shown.stdout.contains(WAITING)
            && shown.stdout.contains("NEW_VARIABLE")
            && shown.stdout.contains("Last queued commit")
            && shown.stdout.contains("Last recorded source check"),
        "{}",
        shown.stdout
    );
    let follow = anima(&hub, &["containers", "apply-follow", APPLICATION, "pinned"]).await;
    assert_eq!(follow.code, 0, "{follow:?}");
    assert!(
        !follow.stderr.contains("controls what"),
        "{}",
        follow.stderr
    );
    let pending = anima(&hub, &["containers", "apply-pending", APPLICATION]).await;
    assert_eq!(pending.code, 0, "{pending:?}");
    let seen = hub.seen();
    assert_eq!(seen[1].variables["follow"], "PINNED");
    assert_eq!(seen[1].variables["applicationId"], APPLICATION);
    assert_eq!(seen[2].variables["applicationId"], APPLICATION);
}

#[tokio::test]
async fn host_039_the_source_tool_reads_names_and_commits_and_no_tool_changes_a_source() {
    let hub = hub().await;
    hub.answer(
        "ApplicationSourceRead",
        data(json!({ "applicationSource": source("AUTO") })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let called = session
        .call(
            "anima_application_source",
            json!({ "application_id": APPLICATION }),
        )
        .await;
    assert_eq!(called["isError"], false, "{called}");
    assert_eq!(called["structuredContent"]["source"]["commit"], APPLIED);
    assert_eq!(called["structuredContent"]["source"]["pending"], WAITING);
    assert_eq!(
        called["structuredContent"]["source"]["checkedAt"],
        "2026-12-04T10:00:00+00:00"
    );
    let tools = session.tool_names().await;
    for closed in ["from_repository", "application_follow", "pending_source"] {
        assert!(!tools.iter().any(|name| name.contains(closed)), "{tools:?}");
    }
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    for read in hub.seen() {
        match read.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            "ApplicationSourceRead" => {
                assert_eq!(read.variables, json!({ "applicationId": APPLICATION }));
            }
            unexpected => panic!("unexpected source operation {unexpected}"),
        }
    }
}

#[tokio::test]
async fn h85_cli_and_mcp_follow_only_the_requested_apply_id() {
    const APPLY: &str = "0190a000-0000-7000-8008-000000000001";
    let hub = hub().await;
    let receipt = request();
    let mut wrong = receipt.clone();
    wrong["id"] = json!("0190a000-0000-7000-8008-000000000099");
    hub.answer(
        "ApplicationApplyStatus",
        data(json!({ "applicationApply": receipt })),
    )
    .answer(
        "ApplicationApplyStatus",
        data(json!({ "applicationApply": wrong })),
    );
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "apply-status",
            APPLY,
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), receipt);

    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let rejected = session
        .call("anima_application_apply_status", json!({ "id": APPLY }))
        .await;
    assert_eq!(rejected["isError"], true);
    assert!(rejected["structuredContent"].is_null());
    session.finish().await;
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|read| read.operation == "ApplicationApplyStatus")
        .collect();
    assert_eq!(reads.len(), 2);
    assert!(reads.iter().all(|read| read.variables["id"] == APPLY));
}
