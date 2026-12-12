//! H74 uses the existing browser approval path and scoped request receipt.

use serde_json::json;

use super::{DEVICE, REQUEST, reply_with_receipt, request};
use crate::kit::{Anima, fake_hub::FakeHub};
use crate::mcp::session::{API_KEY, Desk, hub, hub_holding};

const CATALOGUE_INSTALL: &str = "anima_catalogue_install";

async fn catalogue_install(hub: &FakeHub, flags: &[&str]) -> crate::kit::Outcome {
    let mut args = vec![
        "catalogue",
        "install",
        "vaultwarden",
        "--device",
        DEVICE,
        "--hub",
        &hub.origin,
        "--json",
    ];
    args.extend_from_slice(flags);
    Anima::new().with("ANIMA_TOKEN", API_KEY).run(&args).await
}

#[tokio::test]
async fn h74_cli_and_tool_prepare_only_the_exact_default_recipe_and_follow_it() {
    let hub = hub_holding(json!(["HOSTING_REQUEST"])).await;
    let pending = request();
    reply_with_receipt(&hub, &pending);
    let revision = pending["recipeRevision"]
        .as_str()
        .expect("the fixture revision");
    let receipt = catalogue_install(&hub, &["--request", "--recipe-revision", revision]).await;
    assert_eq!(receipt.code, 0, "{receipt:?}");
    assert_eq!(receipt.json(), pending);
    assert!(receipt.json()["jobId"].is_null());

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let mcp = session
        .call(
            CATALOGUE_INSTALL,
            json!({
                "id": "vaultwarden", "device": DEVICE, "request": true, "recipeRevision": revision,
            }),
        )
        .await;
    assert_eq!(mcp["isError"], false, "{mcp}");
    assert_eq!(mcp["structuredContent"]["request"], receipt.json());
    let followed = session
        .call("anima_hosting_status", json!({"id": REQUEST}))
        .await;
    assert_eq!(followed["isError"], false, "{followed}");
    assert_eq!(
        followed["structuredContent"]["request"]["jobId"],
        "queued-job"
    );
    assert_eq!(followed["structuredContent"]["request"]["jobState"], "DONE");
    assert_eq!(
        followed["structuredContent"]["request"]["applicationId"],
        "0190a000-0000-7000-8002-000000000023"
    );
    session.finish().await;

    assert_scoped_calls(&hub, revision);
}

fn assert_scoped_calls(hub: &FakeHub, revision: &str) {
    let calls = hub.seen();
    let operations: Vec<_> = calls.iter().map(|call| call.operation.as_str()).collect();
    assert_eq!(
        operations,
        [
            "HostingPrepare",
            "Me",
            "KeyPermissions",
            "HostingPrepare",
            "HostingStatus"
        ]
    );
    for call in calls
        .iter()
        .filter(|call| call.operation == "HostingPrepare")
    {
        assert_eq!(
            call.variables,
            json!({"input": {"catalogueInstall": {
                "deviceId": DEVICE, "entryId": "vaultwarden", "recipeRevision": revision,
            }}})
        );
        assert!(call.query.contains("prepareHostingRequest(input: $input)"));
        assert!(!call.query.contains("approveHostingRequest"));
    }
    assert_eq!(
        calls.last().expect("a follow-up").variables,
        json!({"id": REQUEST})
    );
}

#[tokio::test]
async fn h74_ordinary_key_denial_and_explicit_digest_never_fall_back_to_install() {
    use crate::kit::fake_hub::refusal;

    let hub = hub().await;
    hub.answer(
        "CatalogueInstallAsk",
        refusal("FORBIDDEN", "A browser operator queues the install."),
    );
    hub.answer(
        "HostingPrepare",
        refusal("FORBIDDEN", "This key holds no Hosting request permission."),
    );
    let revision = "b".repeat(64);
    let direct = catalogue_install(&hub, &[]).await;
    assert_eq!(direct.code, 5, "{direct:?}");
    let pending = catalogue_install(&hub, &["--request", "--recipe-revision", &revision]).await;
    assert_eq!(pending.code, 5, "{pending:?}");

    let digest = format!("sha256:{}", "0".repeat(64));
    let invalid = catalogue_install(&hub, &["--request", "--digest", &digest]).await;
    assert_ne!(invalid.code, 0, "{invalid:?}");

    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let refused = session
        .call(
            CATALOGUE_INSTALL,
            json!({
                "id": "vaultwarden", "device": DEVICE, "request": true, "recipeRevision": revision,
            }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    let invalid = session
        .call(
            CATALOGUE_INSTALL,
            json!({
                "id": "vaultwarden", "device": DEVICE, "request": true, "digest": digest,
            }),
        )
        .await;
    assert_eq!(invalid["isError"], true, "{invalid}");
    session.finish().await;

    let calls = hub.seen();
    let operations: Vec<_> = calls.iter().map(|call| call.operation.as_str()).collect();
    assert_eq!(
        operations,
        [
            "CatalogueInstallAsk",
            "HostingPrepare",
            "Me",
            "KeyPermissions",
            "HostingPrepare"
        ]
    );
}
