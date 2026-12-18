//! A watch can cross approval once. It never follows a substituted request or operation.
use serde_json::{Value, json};

use super::{APPLICATION, DEVICE, REQUEST, WATCH, apply, request};
use crate::{
    kit::{
        Anima,
        fake_hub::{FakeHub, data},
    },
    mcp::session::{Desk, LOGIN_TOKEN, hub},
};

fn queued(state: &str) -> Value {
    let mut row = request();
    row["state"] = json!("QUEUED");
    row["blocker"] = Value::Null;
    row["jobId"] = json!("queued-job");
    row["applicationId"] = json!(APPLICATION);
    row["jobState"] = json!(state);
    row
}

fn reply(hub: &FakeHub, row: &Value) {
    hub.answer("HostingStatus", data(json!({"hostingRequest": row})));
}

fn only_status(hub: &FakeHub, expected: usize) {
    let mut checks = 0;
    for call in hub.seen() {
        match call.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            "HostingStatus" => {
                checks += 1;
                assert_eq!(call.variables, json!({"id": REQUEST}));
                assert!(!call.query.contains("mutation"));
            }
            other => panic!("unexpected operation {other}"),
        }
    }
    assert_eq!(checks, expected);
}

#[tokio::test]
async fn h169_cli_status_and_mcp_watch_refuse_another_request_before_lookup() {
    let hub = hub().await;
    let mut wrong = queued("DONE");
    wrong["id"] = json!(APPLICATION);
    wrong["reviewPath"] = json!(format!("/hosting/requests/{APPLICATION}"));
    reply(&hub, &wrong);
    let read = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&["hosting", "status", REQUEST, "--hub", &hub.origin, "--json"])
        .await;
    assert_ne!(read.code, 0);
    assert!(!read.stdout.contains(APPLICATION));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let result = session.call(WATCH, json!({"id":REQUEST,"checks":1})).await;
    assert_eq!(result["isError"], true, "{result}");
    assert!(!result.to_string().contains(APPLICATION));
    session.finish().await;
    only_status(&hub, 2);
}

#[tokio::test]
async fn h169_cli_rejects_a_changed_machine_after_review() {
    let hub = hub().await;
    reply(&hub, &request());
    let mut changed = queued("DONE");
    changed["deviceId"] = json!(APPLICATION);
    reply(&hub, &changed);
    let run = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "hosting",
            "watch",
            REQUEST,
            "--checks",
            "2",
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_ne!(run.code, 0);
    assert!(!run.stdout.contains("queued-job"));
    only_status(&hub, 2);
}

#[tokio::test]
async fn h169_mcp_watch_drops_a_replaced_job() {
    let hub = hub().await;
    reply(&hub, &queued("RUNNING"));
    let mut changed = queued("DONE");
    changed["jobId"] = json!("other-job");
    reply(&hub, &changed);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let run = session.call(WATCH, json!({"id":REQUEST,"checks":2})).await;
    assert_eq!(run["isError"], true, "{run}");
    assert!(!run.to_string().contains("other-job"));
    session.finish().await;
    only_status(&hub, 2);
}

#[tokio::test]
async fn h169_hosted_hold_explains_why_approval_cannot_proceed() {
    let hub = hub().await;
    let mut pending = request();
    pending["blocker"] = json!("HOSTED_APPROVAL_UNAVAILABLE");
    reply(&hub, &pending);
    let run = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "hosting",
            "watch",
            REQUEST,
            "--checks",
            "2",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout.contains("Unavailable on this hosted Hub"),
        "{run:?}"
    );
    assert!(!run.stdout.contains("resume"));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let run = session.call(WATCH, json!({"id":REQUEST,"checks":2})).await;
    session.finish().await;
    let result = &run["structuredContent"];
    assert_eq!(result["terminal"], false);
    assert_eq!(result["checks"], 1);
    assert_eq!(result["request"]["blocker"], "HOSTED_APPROVAL_UNAVAILABLE");
    only_status(&hub, 2);
}

#[tokio::test]
async fn h169_apply_failure_after_the_last_check_needs_no_more_polling() {
    let hub = hub().await;
    reply(&hub, &request());
    reply(&hub, &queued("RUNNING"));
    hub.answer("HostingInstallApply", apply(DEVICE, "failed", None));
    let cli = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    let run = cli
        .run(&[
            "hosting",
            "watch",
            REQUEST,
            "--checks",
            "2",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("apply_failed"), "{run:?}");
    assert!(!run.stdout.contains("resume"));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let run = session.call(WATCH, json!({"id":REQUEST,"checks":1})).await;
    session.finish().await;
    let result = &run["structuredContent"];
    assert_eq!(result["terminal"], true);
    assert_eq!(result["request"]["jobState"], "RUNNING");
    assert_eq!(result["install"]["failure"], "apply_failed");
    super::assert_install_reads_are_scoped(&hub, 2);
}

#[tokio::test]
async fn h169_blocked_or_partial_approvals_never_start_an_apply_lookup() {
    let hub = hub().await;
    let cli = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    for (field, value) in [
        ("blocker", json!("HOSTED_APPROVAL_UNAVAILABLE")),
        ("applicationId", Value::Null),
        ("jobId", Value::Null),
        ("reviewPath", json!("/hosting/requests/other")),
    ] {
        let mut changed = queued("DONE");
        changed[field] = value;
        reply(&hub, &changed);
    }
    for _ in 0..4 {
        let run = cli
            .run(&[
                "hosting",
                "watch",
                REQUEST,
                "--checks",
                "1",
                "--hub",
                &hub.origin,
            ])
            .await;
        assert_ne!(run.code, 0);
    }
    only_status(&hub, 4);
}
