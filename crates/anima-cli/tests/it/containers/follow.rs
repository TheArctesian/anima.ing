//! Operator follow CLI accepts safe status in JSON and raw lines only in a foreground terminal.

use serde_json::json;

use super::{APP, DEVICE, TOKEN};
use crate::kit::{
    Anima,
    fake_hub::{FakeHub, data},
};

#[tokio::test]
async fn h92_status_prints_only_the_original_request_receipt() {
    let hub = FakeHub::start().await;
    let request = "0de40f93-4930-4702-8371-6b326bc7d8ab";
    let follow = "a6764633-953c-4b5a-a588-499525245244";
    let canary = "synthetic-private-value";
    hub.answer(
        "ContainerFollowStatus",
        data(json!({
          "containerFollowStatus": {
            "followId": follow, "deviceId": DEVICE, "containerId": APP, "state": "ENDED",
            "expiresAt": "2026-12-11T18:00:00Z", "reason": "EXPIRED",
            "log": canary, "nextCursor": canary
          }
        })),
    );
    let outcome = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "follow",
            "--status",
            request,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.json()["followId"], follow);
    outcome.assert_never_shows(canary);
    let seen = hub.seen();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].operation, "ContainerFollowStatus");
    assert_eq!(seen[0].variables, json!({"request": request}));
}

#[tokio::test]
async fn h92_json_or_redirected_stdout_cannot_start_a_raw_follow() {
    let hub = FakeHub::start().await;
    let cli = Anima::new().with("ANIMA_TOKEN", TOKEN);
    let redirected = cli
        .run(&["containers", "follow", DEVICE, APP, "--hub", &hub.origin])
        .await;
    assert_ne!(redirected.code, 0, "{redirected:?}");
    assert!(
        redirected.stderr.contains("operator terminal"),
        "{redirected:?}"
    );
    let json = cli
        .run(&[
            "containers",
            "follow",
            DEVICE,
            APP,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(json.code, 0, "{json:?}");
    assert!(json.stderr.contains("operator terminal"), "{json:?}");
    assert_eq!(hub.seen().len(), 0);
}
