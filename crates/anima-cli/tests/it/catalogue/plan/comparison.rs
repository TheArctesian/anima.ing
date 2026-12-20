//! H134 compares one fixed recipe, preserving distinct failures on both surfaces.
use super::{
    API_KEY, Desk, FakeHub, TOOL, anima, assert_protocol_only, assert_timestamp, data, fixture,
    hub, refusal, seed,
};
use serde_json::{Value, json};

const A: &str = "cafecafe-0000-4000-8000-000000000001";
const B: &str = "cafecafe-0000-4000-8000-000000000002";
const C: &str = "cafecafe-0000-4000-8000-000000000003";

async fn fleet() -> FakeHub {
    let h = hub().await;
    let scenario = fixture();
    seed(&h, &scenario, &scenario["machine"]);
    h.answer(
        "HostingReadinessDevice",
        refusal("FORBIDDEN", "private-refusal-detail"),
    );
    h.answer(
        "HostingReadinessDevice",
        data(json!({"device":scenario["refused"]})),
    );
    h.answer_device(
        "CataloguePlanInventory",
        B,
        data(json!({"containers":scenario["containers"]})),
    );
    h
}

fn facts(mut plan: Value, h: &FakeHub) -> Value {
    assert_eq!(plan["recipeRevision"], "revision-synthetic-relay");
    assert_eq!(plan["defaultInstall"]["refusal"], "GENERATED_NEEDS_DIGEST");
    assert!(!plan.to_string().contains("private-refusal-detail"));
    assert!(!plan.to_string().contains("synthetic-bind-canary"));
    assert_timestamp(&plan["recipeReadAt"]);
    plan["recipeReadAt"] = Value::Null;
    let rows = plan["machines"].as_array_mut().expect("machine list");
    assert_eq!(rows.len(), 3);
    for (row, (expected, fit)) in
        rows.iter_mut()
            .zip([(A, "Offline"), (C, "Not read"), (B, "Port in use")])
    {
        assert_eq!(row["machineId"], expected);
        assert_eq!(row["portFit"], fit);
        assert_eq!(
            row["platformFit"]["value"]["code"],
            "NOT_FOR_THIS_PROCESSOR"
        );
        for field in [
            "record",
            "publishedPortOverlap",
            "composeAdvertisement",
            "platformFit",
        ] {
            if !row[field]["readAt"].is_null() {
                assert_timestamp(&row[field]["readAt"]);
                row[field]["readAt"] = Value::Null;
            }
        }
    }
    assert_eq!(rows[0]["record"]["value"]["metricsStale"], true);
    assert_eq!(rows[1]["record"]["state"], "refused");
    assert_eq!(rows[2]["composeAdvertisement"]["value"], false);
    assert_read_scope(h);
    plan
}

fn assert_read_scope(h: &FakeHub) {
    let calls = h.seen();
    let count = |name| calls.iter().filter(|r| r.operation == name).count();
    assert_eq!(count("CataloguePlanRecipe"), 1);
    assert_eq!(count("ApplicationApplyTargets"), 1);
    assert_eq!(count("HostingReadinessDevice"), 3);
    assert_eq!(count("CataloguePlanInventory"), 1);
    assert!(calls.iter().all(|r| !r.query.contains("mutation")));
}

#[tokio::test]
async fn h134_comparison_matches_across_cli_and_mcp() {
    let cli = fleet().await;
    let output = anima(
        &cli,
        &[
            "catalogue",
            "plan",
            "relay",
            A,
            "--also",
            C,
            "--also",
            B,
            "--json",
        ],
    )
    .await;
    assert_eq!(output.code, 0, "{output:?}");
    let expected = facts(output.json(), &cli);
    let mcp = fleet().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&mcp, API_KEY, &["--toolsets", "devices"]).await;
    let response = session
        .call(TOOL, json!({"entry":"relay","device":A,"also":[C,B]}))
        .await;
    assert_eq!(response["isError"], false, "{response}");
    assert_eq!(
        facts(response["structuredContent"]["plan"].clone(), &mcp),
        expected
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h224_the_comparison_names_the_setup_only_of_a_machine_whose_record_was_read() {
    let h = fleet().await;
    let output = anima(
        &h,
        &["catalogue", "plan", "relay", A, "--also", C, "--also", B],
    )
    .await;
    assert_eq!(output.code, 0, "{output:?}");
    // A is offline and advertised, C has a refused record, and B is read with no advertisement.
    let pointers: Vec<_> = output
        .stdout
        .lines()
        .filter(|line| line.split_whitespace().next() == Some("Setup"))
        .map(|line| line.trim_start_matches("Setup").trim())
        .collect();
    assert_eq!(
        pointers,
        [format!("anima hosting setup {B}")],
        "{}",
        output.stdout
    );
}

#[tokio::test]
async fn h224_an_offline_machine_with_no_advertisement_names_its_setup_for_the_compose_row() {
    let h = hub().await;
    let scenario = fixture();
    h.answer(
        "CataloguePlanRecipe",
        data(json!({"catalogueEntry": scenario["recipe"]})),
    );
    h.answer(
        "HostingReadinessDevice",
        data(json!({"device": scenario["machine"]})),
    );
    h.answer(
        "HostingReadinessDevice",
        data(json!({"device": scenario["refused"]})),
    );
    h.answer(
        "ApplicationApplyTargets",
        data(json!({"applicationApplyTargets": []})),
    );
    h.answer_device(
        "CataloguePlanInventory",
        B,
        data(json!({"containers": scenario["containers"]})),
    );
    let output = anima(&h, &["catalogue", "plan", "relay", A, "--also", B]).await;
    assert_eq!(output.code, 0, "{output:?}");
    // A is offline, so its Docker row has no step, but its Compose row has the H69 step.
    let pointers: Vec<_> = output
        .stdout
        .lines()
        .filter(|line| line.split_whitespace().next() == Some("Setup"))
        .map(|line| line.trim_start_matches("Setup").trim())
        .collect();
    assert_eq!(
        pointers,
        [
            format!("anima hosting setup {A}"),
            format!("anima hosting setup {B}")
        ],
        "{}",
        output.stdout
    );
}

#[tokio::test]
async fn h134_invalid_selection_never_reaches_the_recipe_or_machine() {
    let h = hub().await;
    let result = anima(
        &h,
        &["catalogue", "plan", "relay", A, "--also", &A.to_uppercase()],
    )
    .await;
    assert_ne!(result.code, 0);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&h, API_KEY, &["--toolsets", "devices"]).await;
    for args in [
        json!({"also":[]}),
        json!({"also":[A]}),
        json!({"also":["Atlas"]}),
        json!({"also":[B],"recipeRevision":"changed"}),
        json!({"also":[B],"overrides":[]}),
        json!({"also":[B,C,A,B,C,A,B,C]}),
    ] {
        let mut request = args;
        request["device"] = json!(A);
        request["entry"] = json!("relay");
        let response = session.call(TOOL, request).await;
        assert_eq!(response["isError"], true, "{response}");
    }
    let _ = session.finish().await;
    assert!(
        h.seen()
            .iter()
            .all(|r| matches!(r.operation.as_str(), "Me" | "KeyPermissions"))
    );
}

#[tokio::test]
async fn h134_incomplete_docker_inventory_never_recommends_a_machine() {
    let scenario = fixture();
    let h = hub().await;
    let mut second = scenario["refused"].clone();
    second["id"] = json!(C);
    h.answer(
        "CataloguePlanRecipe",
        data(json!({"catalogueEntry":scenario["recipe"]})),
    );
    h.answer(
        "HostingReadinessDevice",
        data(json!({"device":scenario["refused"]})),
    );
    h.answer("HostingReadinessDevice", data(json!({"device":second})));
    h.answer(
        "ApplicationApplyTargets",
        refusal("FORBIDDEN", "cannot list targets"),
    );
    h.answer_device(
        "CataloguePlanInventory",
        B,
        data(json!({"containers":[{"name":"broken","ports":["host:invalid->80/tcp"]}]})),
    );
    h.answer_device("CataloguePlanInventory", C, data(json!({"containers":[]})));
    let output = anima(
        &h,
        &["catalogue", "plan", "relay", B, "--also", C, "--json"],
    )
    .await;
    assert_eq!(output.code, 0, "{output:?}");
    let rows = &output.json()["machines"];
    assert_eq!(rows[0]["portFit"], "Not read");
    assert_eq!(rows[0]["publishedPortOverlap"]["value"]["complete"], false);
    assert_eq!(rows[1]["portFit"], "Can run");
    assert_eq!(rows[1]["composeAdvertisement"]["state"], "refused");
    assert_eq!(
        rows[0]["composeAdvertisement"],
        rows[1]["composeAdvertisement"]
    );
}
