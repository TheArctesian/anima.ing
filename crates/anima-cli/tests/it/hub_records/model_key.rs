//! `anima model key` (model-request Section 3.1, L1-9).

use serde_json::json;

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

const VALUE: &str = "anima-mk-fixture-value-not-a-real-key";

fn signed_in() -> Anima {
    Anima::new().with("ANIMA_TOKEN", "login-token-for-model-key-tests")
}

#[tokio::test]
async fn l1_9_show_prints_the_value_alone_and_the_overlap_on_standard_error() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RevealModelKey",
        data(json!({ "revealModelKey": { "version": 2, "value": VALUE } })),
    );
    hub.answer(
        "ModelKeyState",
        data(
            json!({ "modelKey": { "version": 2, "createdAt": "2026-11-28T10:00:00+00:00",
                                    "previousEndsAt": "2026-11-28T11:00:00+00:00" } }),
        ),
    );
    let run = signed_in()
        .run(&["model", "key", "show", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout.trim(), VALUE);
    assert!(run.stderr.contains("version 2"), "{}", run.stderr);
    assert!(run.stderr.contains("11:00:00"), "{}", run.stderr);
    assert!(!run.stderr.contains(VALUE));
}

#[tokio::test]
async fn l1_9_show_omits_times_from_a_different_version() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RevealModelKey",
        data(json!({ "revealModelKey": { "version": 2, "value": VALUE } })),
    );
    hub.answer(
        "ModelKeyState",
        data(
            json!({ "modelKey": { "version": 3, "createdAt": "2026-11-28T10:00:00+00:00",
                                  "previousEndsAt": "2026-11-28T11:00:00+00:00" } }),
        ),
    );
    let text = signed_in()
        .run(&["model", "key", "show", "--hub", &hub.origin])
        .await;
    let json = signed_in()
        .run(&["model", "key", "show", "--json", "--hub", &hub.origin])
        .await;
    assert_eq!(text.code, 0);
    assert_eq!(text.stdout.trim(), VALUE);
    assert_eq!(text.stderr.trim(), "Model key, version 2.");
    assert_eq!(json.code, 0);
    let output: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(
        output,
        json!({ "version": 2, "value": VALUE, "createdAt": null, "previousEndsAt": null }),
    );
}

#[tokio::test]
async fn l1_9_rotate_prints_the_version_and_when_the_old_key_ends_and_no_value() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RotateModelKey",
        data(
            json!({ "rotateModelKey": { "version": 3, "createdAt": "2026-11-28T10:00:00+00:00",
                                          "previousEndsAt": "2026-11-28T11:00:00+00:00" } }),
        ),
    );
    let run = signed_in()
        .run(&["model", "key", "rotate", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains('3'), "{}", run.stdout);
    assert!(run.stdout.contains("2026-11-28T11:00:00"), "{}", run.stdout);
}

#[tokio::test]
async fn l1_9_revoke_says_that_the_old_key_stops_at_once() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RevokeModelKey",
        data(
            json!({ "revokeModelKey": { "version": 4, "createdAt": "2026-11-28T10:00:00+00:00",
                                          "previousEndsAt": null } }),
        ),
    );
    let run = signed_in()
        .run(&["model", "key", "revoke", "--hub", &hub.origin])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stderr.contains("stops working at once"),
        "{}",
        run.stderr
    );
}
