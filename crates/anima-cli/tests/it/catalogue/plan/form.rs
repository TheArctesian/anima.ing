//! H281: the plan names the Compose file that the install takes and why, and a hub from before
//! the task leaves only that row unknown.

use serde_json::json;

use super::{anima, data, fixture, hub, id, refusal, seed};

#[tokio::test]
async fn h281_the_text_plan_names_the_compose_file_and_why_and_an_older_hub_is_unknown() {
    let scenario = fixture();
    let machine = &scenario["machine"];
    let cli = hub().await;
    seed(&cli, &scenario, machine);
    cli.answer("CataloguePlanInventory", data(json!({"containers": []})));
    let result = anima(&cli, &["catalogue", "plan", "relay", id(machine)]).await;
    assert_eq!(result.code, 0, "{result:?}");
    assert!(
        result.stdout.contains(
            "compose.cuda.yaml · the GPU form for CUDA: the machine gives a graphics processor of NVIDIA"
        ),
        "{}",
        result.stdout
    );

    let older = hub().await;
    seed(&older, &scenario, machine);
    older.answer("CataloguePlanInventory", data(json!({"containers": []})));
    older.answer_device(
        "CataloguePlanForm",
        id(machine),
        refusal(
            "GRAPHQL_VALIDATION_FAILED",
            "Unknown field \"installForm\".",
        ),
    );
    let result = anima(
        &older,
        &["catalogue", "plan", "relay", id(machine), "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let plan = result.json();
    assert_eq!(plan["installForm"]["state"], "unknown");
    assert_eq!(plan["composeAdvertisement"]["state"], "observed");
}
