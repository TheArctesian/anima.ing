//! `anima containers back` and `back-status`, and the tools `anima_application_back` and
//! `anima_application_back_status` (task H19; HOST-032, HOST-033; CMD-030; K10 Section 6.4.12).

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

use super::{DEVICE, TOKEN};

const APPLICATION: &str = "0190a000-0000-7000-8009-000000000002";
const BACK: &str = "0190a000-0000-7000-8008-000000000002";

fn back(
    state: &str,
    reason: Option<&str>,
    health: Option<&str>,
    data_not_restored: Option<bool>,
) -> Value {
    json!({ "id": BACK, "applicationId": APPLICATION, "deviceId": DEVICE, "state": state,
            "reason": reason, "health": health, "dataNotRestored": data_not_restored })
}

async fn anima(hub: &FakeHub, args: &[&str]) -> crate::kit::Outcome {
    let mut all = args.to_vec();
    all.extend(["--hub", &hub.origin]);
    Anima::new().with("ANIMA_TOKEN", TOKEN).run(&all).await
}

#[tokio::test]
async fn host_032_back_queues_the_named_application_and_says_that_data_does_not_come_back() {
    let hub = FakeHub::start().await;
    hub.answer(
        "QueueApplicationBack",
        data(json!({ "queueApplicationBack": back("queued", None, None, None) })),
    );
    let run = anima(&hub, &["containers", "back", APPLICATION]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains(BACK), "{}", run.stdout);
    assert!(
        run.stdout.contains("does not bring back data"),
        "{}",
        run.stdout
    );
    let sent = hub.seen().pop().expect("a way back");
    assert_eq!(sent.variables["applicationId"], APPLICATION);
}

#[tokio::test]
async fn host_033_back_status_shows_the_health_and_the_volumes_that_keep_newer_data() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": back("done", None, Some("healthy"), Some(true)) })),
    );
    let run = anima(&hub, &["containers", "back-status", BACK]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("healthy"), "{}", run.stdout);
    assert!(
        run.stdout
            .contains("the volumes keep the data of the newer version"),
        "{}",
        run.stdout
    );
}

#[tokio::test]
async fn host_032_a_way_back_with_nothing_kept_tells_the_next_step_and_an_unknown_id_fails() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": back("refused", Some("nothing_kept"), None, None) })),
    );
    let refused = anima(&hub, &["containers", "back-status", BACK]).await;
    assert_eq!(refused.code, 0, "{refused:?}");
    assert!(
        refused.stdout.contains("No earlier version is kept"),
        "{}",
        refused.stdout
    );
    let empty = FakeHub::start().await;
    empty.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": null })),
    );
    let unknown = anima(&empty, &["containers", "back-status", BACK]).await;
    assert_ne!(unknown.code, 0, "{unknown:?}");
}

#[tokio::test]
async fn k10_6_4_12_an_api_key_may_ask_for_a_way_back_through_the_tool_and_read_its_end() {
    let hub = hub().await;
    hub.answer(
        "QueueApplicationBack",
        data(json!({ "queueApplicationBack": back("queued", None, None, None) })),
    );
    hub.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": back("done", None, Some("no_check"), Some(false)) })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let queued = session
        .call(
            "anima_application_back",
            json!({ "application": APPLICATION }),
        )
        .await;
    assert_eq!(queued["isError"], false, "{queued}");
    assert_eq!(queued["structuredContent"]["back"]["id"], BACK);
    let read = session
        .call("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert_eq!(read["isError"], false, "{read}");
    assert_eq!(read["structuredContent"]["back"]["health"], "no_check");
    assert_eq!(read["structuredContent"]["back"]["dataNotRestored"], false);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h91_cli_and_mcp_follow_one_rollback_and_refuse_a_different_receipt() {
    let hub = hub().await;
    let initial = back("queued", None, None, None);
    let ready = back("done", None, Some("healthy"), Some(true));
    hub.answer(
        "QueueApplicationBack",
        data(json!({ "queueApplicationBack": initial })),
    );
    let mut different = ready.clone();
    different["id"] = json!("another-receipt");
    hub.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": ready })),
    )
    .answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": ready })),
    )
    .answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": different })),
    );
    let queued = anima(&hub, &["application", "rollback", APPLICATION, "--json"]).await;
    assert_eq!(queued.code, 0, "{queued:?}");
    assert_eq!(queued.json()["id"], BACK);
    let checked = anima(&hub, &["application", "rollback-status", BACK, "--json"]).await;
    assert_eq!(checked.code, 0, "{checked:?}");

    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let reply = session
        .call("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert_eq!(reply["structuredContent"]["back"], checked.json());
    let refused = session
        .call("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert_eq!(refused["isError"], true);
    assert!(refused["structuredContent"].is_null());
    session.finish().await;
    assert_eq!(
        hub.seen()
            .iter()
            .filter(|read| read.operation == "QueueApplicationBack")
            .count(),
        1
    );
}

#[tokio::test]
async fn h128_rollback_conflict_returns_no_receipt_or_follow_up_request() {
    const MESSAGE: &str = "Rollback requires a verified installation on this machine.";
    let hub = hub().await;
    for _ in 0..2 {
        hub.answer("QueueApplicationBack", refusal("CONFLICT", MESSAGE));
    }
    let run = anima(&hub, &["application", "rollback", APPLICATION, "--json"]).await;
    assert_ne!(run.code, 0);
    assert_eq!(run.error()["code"], "CONFLICT");
    assert!(run.stderr.contains(MESSAGE));
    assert!(run.stdout.is_empty());

    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let reply = session
        .call(
            "anima_application_back",
            json!({"application": APPLICATION}),
        )
        .await;
    assert_eq!(reply["isError"], true, "{reply}");
    assert!(
        reply["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains(MESSAGE),
        "{reply}"
    );
    assert!(reply["structuredContent"]["back"]["id"].is_null());
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    let operations = hub
        .seen()
        .into_iter()
        .filter(|call| {
            matches!(
                call.operation.as_str(),
                "QueueApplicationBack" | "ApplicationBackStatus"
            )
        })
        .map(|call| call.operation)
        .collect::<Vec<_>>();
    assert_eq!(operations, ["QueueApplicationBack", "QueueApplicationBack"]);
}
