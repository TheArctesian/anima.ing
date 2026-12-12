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
