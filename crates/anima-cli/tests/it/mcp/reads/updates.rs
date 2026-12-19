//! OD-W72, CMD-030: `anima_update_plan` reads the steps that a start would keep, with an API key,
//! and changes nothing; no tool starts a rollout (cli-mcp-plan Section 7).

use serde_json::json;

use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, after_sign_in, assert_protocol_only, hub};

const FIRST: &str = "0190a000-0000-7000-8002-000000000003";

#[tokio::test]
async fn od_w72_the_plan_tool_reads_the_planned_steps_and_starts_nothing() {
    let hub = hub().await;
    let machine = json!({ "deviceId": FIRST, "deviceName": "ollama", "connected": true,
                          "hubComputer": false });
    hub.answer(
        "UpdatePlan",
        data(json!({ "rolloutPlan": {
            "version": "0.3.0", "refusal": null,
            "steps": [{ "machines": [machine] }],
            "leftOut": [{ "deviceId": "d5", "deviceName": "pihole", "reason": "HELD" }],
        } })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(
        names.iter().any(|name| name == "anima_update_plan"),
        "{names:?}"
    );
    assert!(
        !names
            .iter()
            .any(|name| name.contains("rollout") || name == "anima_update_start"),
        "{names:?}"
    );
    let answer = session
        .call(
            "anima_update_plan",
            json!({ "version": "0.3.0", "firstDeviceId": FIRST }),
        )
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    let plan = &answer["structuredContent"]["plan"];
    assert_eq!(plan["steps"][0]["machines"][0]["deviceName"], "ollama");
    assert_eq!(plan["leftOut"][0]["reason"], "HELD");
    assert_eq!(
        hub.sent("UpdatePlan"),
        json!({ "version": "0.3.0", "firstDeviceId": FIRST })
    );
    let asked: Vec<String> = after_sign_in(&hub)
        .into_iter()
        .map(|seen| seen.operation)
        .collect();
    assert_eq!(asked, ["UpdatePlan"], "one read, no mutation");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
