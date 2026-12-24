//! HM-T68: the plan reads the Anima.ing account, never the hub, and the tool starts no sign-in.

use serde_json::json;

use crate::mcp::session::{API_KEY, Desk, hub};

#[tokio::test]
async fn hm_t68_with_no_sign_in_of_the_account_the_plan_tool_says_how_and_asks_the_hub_nothing() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(
        names.iter().any(|name| name == "anima_billing_plan"),
        "{names:?}"
    );
    let asked = hub.seen().len();
    let answer = session.call("anima_billing_plan", json!({})).await;
    assert_eq!(answer["isError"], true, "{answer}");
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("run anima billing login"), "{text}");
    assert_eq!(
        hub.seen().len(),
        asked,
        "the hub holds no figure of the plan"
    );
    session.finish().await;
}

#[tokio::test]
async fn cloud_requires_explicit_toolset_and_cannot_order() {
    let hub = hub().await;
    let desk = Desk::new();
    let mut default = desk.open(&hub, API_KEY, &["--allow-write"]).await;
    assert!(
        !default
            .tool_names()
            .await
            .iter()
            .any(|n| n.starts_with("anima_cloud_") || n == "anima_catalogue_cloud")
    );
    default.finish().await;
    let mut session = desk
        .open(&hub, API_KEY, &["--toolsets", "cloud", "--read-only"])
        .await;
    let mut names = session.tool_names().await;
    names.sort();
    assert_eq!(
        names,
        [
            "anima_catalogue_cloud",
            "anima_cloud_resources",
            "anima_cloud_status"
        ]
    );
    let before = hub.seen().len();
    for (name, args) in [
        ("anima_catalogue_cloud", json!({"id":"dawarich"})),
        ("anima_cloud_resources", json!({"workload":"vpn"})),
        ("anima_cloud_status", json!({"request":"a".repeat(32)})),
    ] {
        let answer = session.call(name, args).await;
        assert_eq!(answer["isError"], true);
        assert!(answer.to_string().contains("anima billing login"));
    }
    let blocked = session
        .call(
            "anima_cloud_status",
            json!({"request":"a".repeat(32),"action":"terminate"}),
        )
        .await;
    assert_eq!(blocked["isError"], true);
    assert_eq!(hub.seen().len(), before);
    session.finish().await;
}
