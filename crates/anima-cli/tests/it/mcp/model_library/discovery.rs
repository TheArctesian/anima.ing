//! Hosting model discovery through the real CLI and MCP entry points (H94).

use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub};

const FEATURED: &str = "unsloth/Qwen3-GGUF";
const COMMUNITY: &str = "community/Qwen3-MLX";
const READ_AT: &str = "2026-12-11T10:00:00Z";

async fn anima(hub: &FakeHub, command: &[&str]) -> Outcome {
    let mut words = command.to_vec();
    words.extend(["--hub", hub.origin.as_str(), "--json"]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&words)
        .await
}

fn search_result() -> Value {
    data(json!({
        "modelHubSearch": {
            "repositories": [{
                "repository": COMMUNITY, "organisation": "community", "approved": false,
                "featured": false, "formats": ["MLX"], "downloads": 120, "likes": 17,
                "task": "text-generation", "baseModel": "Qwen/Qwen3", "licence": "apache-2.0",
                "createdAt": "2026-12-05T12:00:00Z"
            }],
            "readAt": READ_AT,
            "organisationsLeftOut": 0
        }
    }))
}

#[tokio::test]
async fn h94_search_matches_scope_order_limit_and_trust_across_cli_and_mcp() {
    let hub = hub().await;
    hub.answer("ModelHubSearch", search_result());
    let command = anima(
        &hub,
        &[
            "model",
            "search",
            "qwen",
            "--community",
            "--sort",
            "newest",
            "--first",
            "1",
        ],
    )
    .await;
    assert_eq!(command.code, 0, "{command:?}");
    let cli = command.json();
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session
        .call(
            "anima_model_search",
            json!({ "text": "qwen", "community": true, "sort": "newest", "first": 1 }),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    let search = &result["structuredContent"]["search"];
    assert_eq!(search, &cli);
    let repository = &search["repositories"][0];
    assert_eq!(repository["repository"], COMMUNITY);
    assert_eq!(repository["approved"], false);
    assert_eq!(repository["featured"], false);
    assert_eq!(search["readAt"], READ_AT);
    let seen = hub.seen();
    let sent: Vec<_> = seen
        .iter()
        .filter(|request| request.operation == "ModelHubSearch")
        .map(|request| &request.variables)
        .collect();
    let expected = json!({ "text": "qwen", "scope": "COMMUNITY", "sort": "NEWEST", "first": 1 });
    assert_eq!(sent, [&expected, &expected]);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h94_featured_and_community_policy_are_read_only_and_match_cli() {
    let hub = hub().await;
    let featured = json!([FEATURED, "mlx-community/Qwen3-4bit"]);
    hub.answer(
        "ModelFeatured",
        data(json!({ "featuredModelRepositories": featured })),
    );
    hub.answer(
        "ModelCommunity",
        data(json!({ "modelHubCommunitySearch": false })),
    );
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    for (cli, mcp, field, expected) in [
        ("featured", "anima_model_featured", "repositories", featured),
        (
            "community",
            "anima_model_search_settings",
            "communityEnabled",
            json!(false),
        ),
    ] {
        let command = anima(&hub, &["model", cli]).await;
        assert_eq!(command.code, 0, "{command:?}");
        let result = session.call(mcp, json!({})).await;
        assert_eq!(result["isError"], false, "{result}");
        assert_eq!(result["structuredContent"][field], expected);
        assert_eq!(command.json(), expected);
    }
    let mutation = session
        .call("anima_model_search_settings", json!({ "enabled": true }))
        .await;
    assert_eq!(mutation["isError"], true, "{mutation}");
    assert!(hub.seen().iter().all(|request| {
        matches!(
            request.operation.as_str(),
            "Me" | "KeyPermissions" | "ModelFeatured" | "ModelCommunity"
        )
    }));
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h94_search_keeps_the_hub_refusal_when_community_is_off() {
    let hub = hub().await;
    let reason = "Community search is disabled on this hub.";
    hub.answer("ModelHubSearch", refusal("VALIDATION", reason));
    let command = anima(&hub, &["model", "search", "qwen", "--community"]).await;
    assert_ne!(command.code, 0, "{command:?}");
    assert!(command.stderr.contains(reason), "{command:?}");
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session
        .call("anima_model_search", json!({ "community": true }))
        .await;
    assert_eq!(result["isError"], true, "{result}");
    assert!(result.to_string().contains(reason), "{result}");
    assert!(
        !hub.seen()
            .iter()
            .any(|request| request.operation == "ModelSetCommunity")
    );
}
