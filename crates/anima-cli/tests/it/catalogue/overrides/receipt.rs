//! The CLI and MCP keep a prepared receipt only when it names the exact reviewed plan (H177).
//!
//! The CLI and the MCP tool are the production code; the Hub is the fake Hub of the kit, which
//! answers with a receipt that a Hub or a proxy changed.

use serde_json::{Value, json};

use super::{DEVICE, KEY, anima, plans};
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub_holding};

const CHANGED: &str = "The Hub returned a different Catalogue override binding.";

#[tokio::test]
async fn h177_cli_and_mcp_refuse_a_receipt_for_another_port_or_plan() {
    let hub = hub_holding(json!(["CATALOGUE_OVERRIDE_REQUEST"])).await;
    let (plan, pending) = plans();
    let mut moved = pending.clone();
    moved["plan"]["effective"][0]["effective"]["publishedPort"] = json!(41002);
    let mut other = pending.clone();
    other["plan"]["digest"] = json!("d".repeat(64));
    for receipt in [&moved, &other, &moved, &other] {
        hub.answer(
            "CatalogueOverridePrepare",
            data(json!({ "prepareCatalogueOverride": receipt })),
        );
    }
    let digest = plan["digest"].as_str().unwrap();
    let revision = plan["recipeRevision"].as_str().unwrap();

    for _ in 0..2 {
        let run = apply_with_cli(&hub, revision, digest).await;
        assert_eq!(run.code, 6, "{run:?}");
        assert!(run.stderr.contains(CHANGED), "{run:?}");
    }
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    for _ in 0..2 {
        let reply = apply_with_mcp(&mut session, revision, digest).await;
        assert_eq!(reply["isError"], true, "{reply}");
        assert!(reply.to_string().contains(CHANGED), "{reply}");
    }
    session.finish().await;
}

async fn apply_with_cli(hub: &FakeHub, revision: &str, digest: &str) -> crate::kit::Outcome {
    anima(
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
            revision,
            "--plan-digest",
            digest,
            "--idempotency-key",
            KEY,
            "--json",
        ],
    )
    .await
}

async fn apply_with_mcp(
    session: &mut crate::mcp::session::Session,
    revision: &str,
    digest: &str,
) -> Value {
    session
        .call(
            "anima_catalogue_apply",
            json!({
                "entry": "relay", "device": DEVICE, "recipeRevision": revision,
                "overrides": [{"slot": "local-port", "value": {"publishedPort": 41001}}],
                "planDigest": digest, "idempotencyKey": KEY,
            }),
        )
        .await
}
