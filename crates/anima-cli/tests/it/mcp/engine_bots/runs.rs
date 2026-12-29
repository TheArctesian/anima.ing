//! THR-296, TH234: `anima_bot_runs` reads how each run of a bot ended.

use serde_json::{Value, json};

use super::{BOT, listed};
use crate::kit::fake_hub::data;
use crate::mcp::engine::{sent, structured};
use crate::mcp::session::{Desk, LOGIN_TOKEN, hub};

#[tokio::test]
async fn thr_296_bot_runs_pages_filters_by_result_and_keeps_the_fixed_words() {
    let hub = hub().await;
    listed(&hub);
    let node = json!({ "id": "run-1", "trigger": null, "thread": "thread-9", "deviceId": null,
        "startedAt": "2026-12-08T11:00:00Z", "endedAt": "2026-12-08T11:02:05Z",
        "result": "FAILED", "reason": "TIMED_OUT" });
    hub.answer(
        "BotRuns",
        data(json!({ "botRuns": { "nodes": [node],
            "pageInfo": { "hasNextPage": true, "endCursor": "c-2" } } })),
    );
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call(
            "anima_bot_runs",
            json!({ "bot": "nightly", "result": "FAILED", "limit": 5, "after": "c-1" }),
        )
        .await;
    let result = structured(&answer);
    assert_eq!(result["runs"], json!([node]));
    assert_eq!(result["nextCursor"], "c-2");
    assert_eq!(
        sent(&hub, "BotRuns")[0],
        json!({ "bot": BOT, "result": "FAILED", "first": 5, "after": "c-1" })
    );
    session.finish().await;
}

#[tokio::test]
async fn thr_296_bot_runs_shows_an_active_run_with_no_end_and_the_last_page_with_no_cursor() {
    let hub = hub().await;
    listed(&hub);
    let node = json!({ "id": "run-2", "trigger": null, "thread": null, "deviceId": "device-7",
        "startedAt": "2026-12-08T11:00:00Z", "endedAt": null, "result": null, "reason": null });
    hub.answer(
        "BotRuns",
        data(json!({ "botRuns": { "nodes": [node],
            "pageInfo": { "hasNextPage": false, "endCursor": "c-1" } } })),
    );
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call("anima_bot_runs", json!({ "bot": "nightly" }))
        .await;
    let result = structured(&answer);
    assert_eq!(result["runs"][0]["result"], Value::Null);
    assert_eq!(result["nextCursor"], Value::Null);
    let wrong = session
        .call(
            "anima_bot_runs",
            json!({ "bot": "nightly", "result": "BROKEN" }),
        )
        .await;
    assert_eq!(wrong["isError"], true, "{wrong}");
    session.finish().await;
}
