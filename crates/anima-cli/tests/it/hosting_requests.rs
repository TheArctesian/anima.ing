mod catalogue;

use serde_json::{Value, json};

use crate::kit::{
    Anima,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, hub, hub_holding};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const REQUEST: &str = "0190a000-0000-7000-8002-000000000021";
const APPLICATION: &str = "0190a000-0000-7000-8002-000000000031";
const PREPARE: &str = "anima_hosting_request";
const WATCH: &str = "anima_hosting_watch";

fn request() -> Value {
    json!({
        "id": REQUEST, "action": "CATALOGUE_INSTALL", "revision": 1,
        "expiresAt": "2026-12-12T00:00:00Z", "state": "PENDING_REVIEW",
        "reviewPath": format!("/hosting/requests/{REQUEST}"),
        "blocker": "OPERATOR_APPROVAL_REQUIRED",
        "deviceId": DEVICE, "deviceName": "atlas", "entryId": "vaultwarden",
        "entryName": "Vaultwarden", "entryVersion": "1.34.3", "recipeRevision": "b".repeat(64),
        "needsOpenToNetwork": true, "jobId": null, "applicationId": null, "jobState": null,
    })
}

fn reply_with_receipt(hub: &FakeHub, pending: &Value) {
    let mut finished = pending.clone();
    finished["state"] = json!("QUEUED");
    finished["blocker"] = Value::Null;
    finished["jobId"] = json!("queued-job");
    finished["applicationId"] = json!(APPLICATION);
    finished["jobState"] = json!("DONE");
    hub.answer(
        "HostingCatalogueRevision",
        data(json!({ "catalogueEntry": { "hostingRevision": pending["recipeRevision"] } })),
    );
    hub.answer(
        "HostingPrepare",
        data(json!({ "prepareHostingRequest": pending })),
    );
    hub.answer("HostingStatus", data(json!({ "hostingRequest": finished })));
}

fn apply(device: &str, state: &str, health: Option<&str>) -> Value {
    data(json!({
        "applicationApply": {
            "id": "queued-job", "applicationId": APPLICATION, "deviceId": device,
            "state": state, "health": health,
            "reason": "do not repeat machine text",
        }
    }))
}

fn assert_install_reads_are_scoped(hub: &FakeHub, expected_reads: usize) {
    let reads: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|call| call.operation == "HostingInstallApply")
        .collect();
    assert_eq!(reads.len(), expected_reads);
    for call in reads {
        assert_eq!(call.variables, json!({ "id": "queued-job" }));
        assert!(!call.query.contains("reason") && !call.query.contains("log"));
    }
}

#[tokio::test]
async fn h65_cli_and_mcp_follow_the_same_scoped_review_and_job_receipt() {
    let hub = hub().await;
    reply_with_receipt(&hub, &request());
    hub.answer(
        "HostingInstallApply",
        apply(DEVICE, "done", Some("unhealthy")),
    );

    let anima = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    let prepared = anima
        .run(&[
            "hosting",
            "request",
            DEVICE,
            "vaultwarden",
            "--hub",
            &hub.origin,
            "--json",
        ])
        .await;
    assert_eq!(prepared.code, 0, "{prepared:?}");
    let watched = anima
        .run(&["hosting", "watch", REQUEST, "--hub", &hub.origin, "--json"])
        .await;
    assert_eq!(watched.code, 0, "{watched:?}");
    assert_eq!(watched.json()["terminal"], true);
    assert_eq!(
        watched.json()["install"],
        json!({
            "operation_id": "queued-job", "observation": "observed", "state": "done",
            "failure": null, "observed_health": "unhealthy",
        })
    );

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let asked = session
        .call(PREPARE, json!({"device": DEVICE, "entry": "vaultwarden"}))
        .await;
    assert_eq!(
        asked["structuredContent"]["request"],
        prepared.json(),
        "{asked}"
    );
    let followed = session
        .call(WATCH, json!({"id": REQUEST, "checks": 2}))
        .await;
    assert_eq!(followed["structuredContent"], watched.json(), "{followed}");
    session.finish().await;
    assert!(
        hub.seen()
            .iter()
            .all(|call| call.operation != "ApproveHostingReview")
    );
    assert_install_reads_are_scoped(&hub, 2);
}

#[tokio::test]
async fn h76_watch_resumes_the_same_read_after_refusal_and_discards_unbound_data() {
    let hub = hub().await;
    reply_with_receipt(&hub, &request());
    hub.answer(
        "HostingInstallApply",
        refusal("FORBIDDEN", "private denial detail"),
    );
    hub.answer(
        "HostingInstallApply",
        apply("different-device", "done", Some("healthy")),
    );
    hub.answer("HostingInstallApply", apply(DEVICE, "failed", None));
    let anima = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    let args = [
        "hosting",
        "watch",
        REQUEST,
        "--checks",
        "1",
        "--hub",
        &hub.origin,
        "--json",
    ];
    let unavailable = json!({
        "operation_id": "queued-job", "observation": "unavailable", "state": null,
        "failure": null, "observed_health": null,
    });
    for expected in [
        unavailable.clone(),
        unavailable,
        json!({
            "operation_id": "queued-job", "observation": "observed", "state": "failed",
            "failure": "apply_failed", "observed_health": null,
        }),
    ] {
        let read = anima.run(&args).await;
        assert_eq!(read.code, 0, "{read:?}");
        assert_eq!(read.json()["install"], expected);
    }
    assert!(hub.seen().iter().all(|call| matches!(
        call.operation.as_str(),
        "HostingStatus" | "HostingInstallApply"
    )));
    assert_install_reads_are_scoped(&hub, 3);
}

#[tokio::test]
async fn h76_pending_request_has_no_install_observation() {
    let hub = hub().await;
    hub.answer(
        "HostingStatus",
        data(json!({ "hostingRequest": request() })),
    );
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let followed = session
        .call(WATCH, json!({ "id": REQUEST, "checks": 1 }))
        .await;
    let result = &followed["structuredContent"];
    assert_eq!(result["request"]["state"], "PENDING_REVIEW");
    assert_eq!(result["terminal"], false);
    assert!(result.get("install").is_none());
    assert!(
        hub.seen()
            .iter()
            .all(|call| call.operation != "HostingInstallApply")
    );
    session.finish().await;
}

#[tokio::test]
async fn h65_mcp_hides_scoped_request_tools_for_ordinary_keys() {
    const SCOPED_TOOLS: [&str; 4] = [
        "anima_hosting_capabilities",
        "anima_hosting_request",
        "anima_hosting_status",
        "anima_hosting_watch",
    ];
    let ordinary_hub = hub().await;
    let desk = Desk::new();
    let policy = json!({ "read": "allow", "change": "allow" });
    desk.save_permissions(&ordinary_hub.origin, &policy);
    let (mut session, _) = desk.start(&ordinary_hub, API_KEY, &[]).await;
    let ordinary = session.tool_names().await;
    for name in SCOPED_TOOLS {
        assert!(!ordinary.iter().any(|tool| tool == name), "{name}");
    }
    assert!(
        ordinary
            .iter()
            .any(|tool| tool == "anima_hosting_readiness")
    );
    session.finish().await;

    let hub = hub_holding(json!(["HOSTING_REQUEST"])).await;
    desk.save_permissions(&hub.origin, &policy);
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let opted_in = session.tool_names().await;
    for name in SCOPED_TOOLS {
        assert!(opted_in.iter().any(|tool| tool == name), "{name}");
    }
    session.finish().await;
}

#[tokio::test]
async fn h65_ask_and_off_cannot_prepare_until_the_local_operator_allows_it() {
    let hub = hub().await;
    let pending = request();
    hub.answer(
        "HostingPrepare",
        data(json!({ "prepareHostingRequest": pending })),
    );
    let input = json!({
        "device": DEVICE, "entry": "vaultwarden", "recipeRevision": pending["recipeRevision"],
    });

    for policy in ["ask", "off"] {
        let desk = Desk::asking();
        desk.save_permissions(&hub.origin, &json!({ "change": policy }));
        let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
        let before = hub.seen().len();
        session.approval = Some(json!({ "action": "decline" }));
        let refused = session.call(PREPARE, input.clone()).await;
        assert_eq!(refused["isError"], true, "{refused}");
        assert_eq!(hub.seen().len(), before);
        assert_eq!(session.asked.len(), usize::from(policy == "ask"));
        if policy == "ask" {
            session.approval = Some(json!({ "action": "accept", "content": { "approve": true } }));
            let prepared = session.call(PREPARE, input.clone()).await;
            assert_eq!(
                prepared["structuredContent"]["request"], pending,
                "{prepared}"
            );
            assert_eq!(hub.seen().len(), before + 1);
        }
        session.finish().await;
    }
    assert_eq!(
        hub.seen()
            .iter()
            .filter(|call| call.operation == "HostingPrepare")
            .count(),
        1
    );
}
