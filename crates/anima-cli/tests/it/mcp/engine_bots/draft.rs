//! THR-295, TH233: `anima_bot_draft` is a read tool. It makes nothing and calls no root of the
//! hub; it refuses a wrong value and names what the draft leaves out.

use serde_json::json;

use super::super::engine::structured;
use super::super::session::{API_KEY, Desk, hub};

#[tokio::test]
async fn th233_a_read_key_drafts_a_bot_and_the_hub_hears_nothing() {
    let hub = hub().await;
    let mut session = Desk::new().start(&hub, API_KEY, &[]).await.0;
    let before = hub.seen().len();
    let answer = session
        .call(
            "anima_bot_draft",
            json!({ "name": "nightly-tests", "instructions": "Fix the failing tests.",
                    "schedule": { "time": "03:00", "days": ["MONDAY"], "timeZone": "Europe/Berlin" } }),
        )
        .await;
    let result = structured(&answer);
    assert_eq!(result["missing"], json!(["repository"]));
    assert_eq!(result["draft"]["name"], "nightly-tests");
    assert_eq!(result["draft"]["schedule"]["time"], "03:00");
    let refused = session
        .call("anima_bot_draft", json!({ "name": "Nightly Tests" }))
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(
        hub.seen().len(),
        before,
        "a draft reads nothing from the hub"
    );
    session.finish().await;
}
