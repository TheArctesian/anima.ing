//! The shipped CLI and stdio MCP run the same inert proposal and scoped receipt.

use graphql_parser::query::{Definition, parse_query};
use serde_json::{Value, json};

use super::anima;
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub, hub_holding};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const REQUEST: &str = "0190a000-0000-7000-8002-000000000004";
const APPLICATION: &str = "0190a000-0000-7000-8002-000000000006";
const KEY: &str = "00000000-0000-4000-8000-000000000001";

fn plans() -> (Value, Value) {
    let base = |value| {
        json!({
            "__typename": "CatalogueOverridePortValue",
            "service":"relay","publishedPort":value,"containerPort":8080,
            "protocol":"TCP","bindScope":"LOOPBACK_IPV4",
        })
    };
    let plan = json!({
        "digest":"a".repeat(64),"entryId":"relay","entryName":"Relay","entryVersion":"1.2",
        "recipeRevision":"b".repeat(64),"deviceId":DEVICE,"deviceName":"Lab",
        "imageDigests":[format!("sha256:{}", "c".repeat(64))],"needsOpenToNetwork":false,
        "effective":[{"slot":"local-port","label":"Loopback port","default":base(8080),"effective":base(41001)}],
    });
    let pending = json!({
        "id": REQUEST, "revision":1,"expiresAt":"2026-12-11T22:30:00Z",
        "state":"PENDING_REVIEW","blocker":"OPERATOR_APPROVAL_REQUIRED",
        "reviewPath":format!("/hosting/catalogue/overrides/{REQUEST}"),
        "applicationId":APPLICATION,"plan":plan,"admission":{"state":"NOT_CHECKED","readAt":null,"expiresAt":null},
        "jobId":null,"jobState":null,"outcome":null,"health":null,
    });
    (plan, pending)
}

fn seed(hub: &FakeHub, plan: &Value, pending: &Value) {
    hub.answer(
        "CatalogueOverridePreview",
        data(json!({ "catalogueOverridePlan": plan })),
    );
    hub.answer(
        "CatalogueOverridePrepare",
        data(json!({ "prepareCatalogueOverride": pending })),
    );
    hub.answer(
        "CatalogueOverrideReceipt",
        data(json!({ "catalogueOverrideRequest": pending })),
    );
}

#[tokio::test]
async fn h75_cli_and_mcp_submit_and_follow_the_same_typed_proposal() {
    let hub = hub_holding(json!(["CATALOGUE_OVERRIDE_REQUEST"])).await;
    let (plan, pending) = plans();
    seed(&hub, &plan, &pending);
    prove_cli(&hub, &plan, &pending).await;
    prove_mcp(&hub, &plan, &pending).await;

    let results = hub.seen();
    let operations: Vec<_> = results.iter().map(|call| call.operation.as_str()).collect();
    assert_eq!(
        operations,
        [
            "CatalogueOverridePreview",
            "CatalogueOverridePrepare",
            "CatalogueOverrideReceipt",
            "Me",
            "KeyPermissions",
            "CatalogueOverridePreview",
            "CatalogueOverridePrepare",
            "CatalogueOverrideReceipt",
        ]
    );
    for call in results
        .iter()
        .filter(|call| call.operation.starts_with("CatalogueOverride"))
    {
        let document = parse_query::<String>(&call.query).expect("K1 document parses");
        let operations = document
            .definitions
            .iter()
            .filter(|definition| matches!(definition, Definition::Operation(_)));
        assert_eq!(
            operations.count(),
            1,
            "{} must send only its own operation",
            call.operation
        );
    }
    let changes = json!([{"slot":"local-port","value":{"publishedPort":41001}}]);
    assert_eq!(results[0].variables["input"]["changes"], changes);
    assert_eq!(
        results[1].variables["input"]["proposal"]["changes"],
        changes
    );
    assert_eq!(results[0].variables, results[5].variables);
    assert_eq!(results[1].variables, results[6].variables);
    assert_eq!(results[2].variables, results[7].variables);
}

async fn prove_cli(hub: &FakeHub, plan: &Value, pending: &Value) {
    let rev = plan["recipeRevision"].as_str().unwrap();
    let digest = plan["digest"].as_str().unwrap();
    let preview = anima(
        hub,
        &[
            "catalogue",
            "plan",
            "relay",
            DEVICE,
            "--port",
            "local-port=41001",
            "--recipe-revision",
            rev,
            "--json",
        ],
    )
    .await;
    assert_eq!(preview.code, 0, "{preview:?}");
    assert_eq!(preview.json(), *plan);
    let apply = anima(
        hub,
        &[
            "catalogue",
            "apply",
            "relay",
            DEVICE,
            "--request",
            "--port",
            "local-port=41001",
            "--recipe-revision",
            rev,
            "--plan-digest",
            digest,
            "--idempotency-key",
            KEY,
            "--json",
        ],
    )
    .await;
    assert_eq!(apply.code, 0, "{apply:?}");
    assert_eq!(apply.json(), *pending);
    let followed = anima(hub, &["catalogue", "override-status", REQUEST, "--json"]).await;
    assert_eq!(followed.json(), *pending);
}

async fn prove_mcp(hub: &FakeHub, plan: &Value, pending: &Value) {
    let rev = plan["recipeRevision"].as_str().unwrap();
    let digest = plan["digest"].as_str().unwrap();
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(hub, API_KEY, &[]).await;
    let changes = json!([{"slot":"local-port","value":{"publishedPort":41001}}]);
    let mcp_plan = session
        .call(
            "anima_catalogue_plan",
            json!({
                "entry":"relay","device":DEVICE,"recipeRevision":rev,"overrides":changes,
            }),
        )
        .await;
    assert_eq!(mcp_plan["structuredContent"]["plan"], *plan, "{mcp_plan}");
    let mcp_prepare = session
        .call(
            "anima_catalogue_apply",
            json!({
                "entry":"relay","device":DEVICE,"recipeRevision":rev,"overrides":changes,
                "planDigest":digest,"idempotencyKey":KEY,
            }),
        )
        .await;
    assert_eq!(
        mcp_prepare["structuredContent"]["request"], *pending,
        "{mcp_prepare}"
    );
    let mcp_read = session
        .call("anima_catalogue_override_status", json!({"id":REQUEST}))
        .await;
    assert_eq!(
        mcp_read["structuredContent"]["request"], *pending,
        "{mcp_read}"
    );
    session.finish().await;
}

#[tokio::test]
async fn h75_ordinary_keys_and_off_policy_have_no_override_prepare() {
    let without = hub().await;
    let desk = Desk::new();
    let (mut ordinary, _) = desk.start(&without, API_KEY, &["--allow-write"]).await;
    let tools = ordinary.tool_names().await;
    for name in ["anima_catalogue_apply", "anima_catalogue_override_status"] {
        assert!(!tools.iter().any(|tool| tool == name));
    }
    ordinary.finish().await;

    let holding = hub_holding(json!(["CATALOGUE_OVERRIDE_REQUEST"])).await;
    let desk = Desk::new();
    let (mut off, _) = desk.start(&holding, API_KEY, &["--read-only"]).await;
    let tools = off.tool_names().await;
    assert!(
        tools
            .iter()
            .any(|tool| tool == "anima_catalogue_override_status")
    );
    assert!(!tools.iter().any(|tool| tool == "anima_catalogue_apply"));
    off.finish().await;
    assert!(
        holding
            .seen()
            .iter()
            .all(|call| matches!(call.operation.as_str(), "Me" | "KeyPermissions"))
    );
}

mod receipt;
