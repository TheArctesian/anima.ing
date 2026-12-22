//! H315 (HOST-064): the plan says whether the images of the file that the install takes have a
//! build for the processor of the machine, and a hub from before the task leaves only that row
//! unknown.

use serde_json::json;

use super::{anima, data, fixture, hub, id, refusal, seed};

#[tokio::test]
async fn h315_the_text_plan_names_the_processor_and_the_services_with_no_build() {
    let scenario = fixture();
    let machine = &scenario["machine"];
    let cli = hub().await;
    seed(&cli, &scenario, machine);
    cli.answer("CataloguePlanInventory", data(json!({"containers": []})));
    let result = anima(&cli, &["catalogue", "plan", "relay", id(machine), "--json"]).await;
    assert_eq!(result.code, 0, "{result:?}");
    let observed = &result.json()["platformFit"];
    assert_eq!(observed["state"], "observed");
    assert_eq!(observed["value"], scenario["platform"]);
    let result = anima(&cli, &["catalogue", "plan", "relay", id(machine)]).await;
    assert_eq!(result.code, 0, "{result:?}");
    assert!(
        result
            .stdout
            .contains("Not for this processor · no linux/arm64 build of relay"),
        "{}",
        result.stdout
    );

    let unread = hub().await;
    seed(&unread, &scenario, machine);
    unread.answer("CataloguePlanInventory", data(json!({"containers": []})));
    unread.answer_device(
        "CataloguePlanPlatform",
        id(machine),
        data(json!({"catalogueEntry": {"platformFit": {
            "code": "UNKNOWN", "platform": null, "file": "compose.yaml", "services": [],
            "reason": "The processor of the machine is not read."
        }}})),
    );
    let result = anima(&unread, &["catalogue", "plan", "relay", id(machine)]).await;
    assert_eq!(result.code, 0, "{result:?}");
    let row = result
        .stdout
        .lines()
        .find(|line| line.starts_with("Processor"))
        .expect("a Processor row");
    assert!(
        row.contains("The processor of the machine is not read."),
        "{row}"
    );
}

#[tokio::test]
async fn h315_an_older_hub_leaves_only_the_processor_unknown() {
    let scenario = fixture();
    let machine = &scenario["machine"];
    let older = hub().await;
    seed(&older, &scenario, machine);
    older.answer("CataloguePlanInventory", data(json!({"containers": []})));
    older.answer_device(
        "CataloguePlanPlatform",
        id(machine),
        refusal(
            "GRAPHQL_VALIDATION_FAILED",
            "Unknown field \"platformFit\".",
        ),
    );
    let result = anima(
        &older,
        &["catalogue", "plan", "relay", id(machine), "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let plan = result.json();
    assert_eq!(plan["platformFit"]["state"], "unknown");
    assert_eq!(plan["installForm"]["state"], "observed");
}
