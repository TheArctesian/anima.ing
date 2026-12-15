//! `anima containers back` and `back-status`, and the tools `anima_application_back` and
//! `anima_application_back_status` (task H19; HOST-032, HOST-033; CMD-030; K10 Section 6.4.12).

use serde_json::{Value, json};

use crate::kit::Outcome;
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub};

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

async fn anima(hub: &FakeHub, line: &str) -> Outcome {
    hub.operator(TOKEN).run(line).await
}

#[tokio::test]
async fn host_032_back_queues_the_named_application_and_says_that_data_does_not_come_back() {
    let hub = FakeHub::start().await;
    hub.answer(
        "QueueApplicationBack",
        data(json!({ "queueApplicationBack": back("queued", None, None, None) })),
    );
    let run = anima(&hub, &format!("containers back {APPLICATION}")).await;
    run.succeeds().prints(&[BACK, "does not bring back data"]);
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
    let run = anima(&hub, &format!("containers back-status {BACK}")).await;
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
    let refused = anima(&hub, &format!("containers back-status {BACK}")).await;
    refused.succeeds().prints(&["No earlier version is kept"]);
    let empty = FakeHub::start().await;
    empty.answer(
        "ApplicationBackStatus",
        data(json!({ "applicationBack": null })),
    );
    let unknown = anima(&empty, &format!("containers back-status {BACK}")).await;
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
    let mut session = Desk::new().open(&hub, API_KEY, &["--allow-write"]).await;
    let queued = session
        .tool(
            "anima_application_back",
            json!({ "application": APPLICATION }),
        )
        .await;
    assert_eq!(queued["back"]["id"], BACK);
    let read = session
        .tool("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert_eq!(read["back"]["health"], "no_check");
    assert_eq!(read["back"]["dataNotRestored"], false);
    session.end(API_KEY).await;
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
    let queued = anima(&hub, &format!("application rollback {APPLICATION} --json")).await;
    assert_eq!(queued.succeeds().json()["id"], BACK);
    let checked = anima(&hub, &format!("application rollback-status {BACK} --json")).await;
    checked.succeeds();

    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let reply = session
        .call("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert_eq!(reply["structuredContent"]["back"], checked.json());
    let refused = session
        .refused("anima_application_back_status", json!({ "id": BACK }))
        .await;
    assert!(refused["structuredContent"].is_null());
    session.end(API_KEY).await;
    assert_eq!(
        hub.seen()
            .iter()
            .filter(|read| read.operation == "QueueApplicationBack")
            .count(),
        1
    );
}
