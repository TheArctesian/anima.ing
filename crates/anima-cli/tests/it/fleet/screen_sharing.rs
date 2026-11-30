//! LVS-010, CMD-020, CMD-021: the setup starts, waits for the daemon and never shows a password.

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-screen-sharing-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

fn signed_in() -> Anima {
    Anima::new().with("ANIMA_TOKEN", TOKEN)
}

fn setup(state: &str, message: Option<&str>) -> Value {
    json!({ "state": state, "requestedAt": "2026-11-28T09:00:00+00:00",
            "finishedAt": (state != "PENDING").then_some("2026-11-28T09:00:05+00:00"),
            "message": message })
}

fn started(state: &str) -> Value {
    data(json!({ "setUpScreenSharing": setup(state, None) }))
}

fn device(setup: &Value, source: &Value) -> Value {
    let stored = !source.is_null();
    data(
        json!({ "device": { "id": DEVICE, "name": "pop-os", "screenSharingSetup": setup,
        "vnc": { "enabled": true, "port": 5900, "username": null,
                 "credentialStored": stored, "credentialSource": source } } }),
    )
}

/// The selections of each document sent, without its comments.
fn queries(hub: &FakeHub) -> Vec<String> {
    hub.seen()
        .into_iter()
        .map(|seen| {
            (seen.query.lines())
                .filter(|line| !line.trim_start().starts_with('#'))
                .collect()
        })
        .collect()
}

#[tokio::test]
async fn lvs_010_set_up_starts_the_setup_and_says_how_to_see_the_answer() {
    let hub = FakeHub::start().await;
    hub.answer("ScreenSharingSetUp", started("PENDING"));
    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "set-up",
            DEVICE,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("PENDING"), "{}", run.stdout);
    assert!(
        run.stderr
            .contains("anima device screen-sharing status 0190a000"),
        "{}",
        run.stderr
    );
    let sent = hub.seen().pop().expect("a request");
    assert_eq!(sent.operation, "ScreenSharingSetUp");
    assert_eq!(sent.variables["deviceId"], DEVICE);
}

#[tokio::test]
async fn lvs_010_set_up_wait_reads_until_the_daemon_answered() {
    let hub = FakeHub::start().await;
    hub.answer("ScreenSharingSetUp", started("PENDING"));
    hub.answer(
        "ScreenSharingStatus",
        device(&setup("PENDING", None), &Value::Null),
    )
    .answer(
        "ScreenSharingStatus",
        device(
            &setup("SET", Some("krfb listens on 5900.")),
            &json!("DAEMON"),
        ),
    );
    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "set-up",
            DEVICE,
            "--wait",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json()["state"], "SET");
    assert_eq!(run.json()["message"], "krfb listens on 5900.");
    let polls = hub
        .seen()
        .iter()
        .filter(|seen| seen.operation == "ScreenSharingStatus")
        .count();
    assert_eq!(polls, 2);
    assert!(
        queries(&hub)
            .iter()
            .all(|query| !query.to_lowercase().contains("password")),
        "no document selects a password"
    );
}

#[tokio::test]
async fn lvs_002_a_device_with_no_vnc_server_ends_with_exit_1_and_the_message() {
    let hub = FakeHub::start().await;
    hub.answer("ScreenSharingSetUp", started("PENDING"));
    hub.answer(
        "ScreenSharingStatus",
        device(
            &setup("NO_SERVER", Some("Install the package krfb.")),
            &Value::Null,
        ),
    );
    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "set-up",
            DEVICE,
            "--wait",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 1, "{run:?}");
    assert!(
        run.stdout.contains("NO_SERVER") && run.stdout.contains("Install the package krfb."),
        "{}",
        run.stdout
    );
}

#[tokio::test]
async fn cmd_021_a_device_that_is_not_linux_keeps_the_hub_refusal() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ScreenSharingSetUp",
        refusal(
            "VALIDATION",
            "Screen sharing setup needs a Linux device with a daemon.",
        ),
    );
    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "set-up",
            DEVICE,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(
        run.stderr.contains("needs a Linux device"),
        "{}",
        run.stderr
    );

    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "set-up",
            DEVICE,
            "--timeout",
            "5",
        ])
        .await;
    assert_eq!(run.code, 2, "--timeout needs --wait: {run:?}");
}

#[tokio::test]
async fn lvs_010_status_shows_the_setup_and_who_set_the_credential() {
    let hub = FakeHub::start().await;
    hub.answer("ScreenSharingStatus", device(&Value::Null, &Value::Null))
        .answer(
            "ScreenSharingStatus",
            device(&setup("SET", None), &json!("DAEMON")),
        );
    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "status",
            DEVICE,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("never asked"), "{}", run.stdout);
    assert!(run.stdout.contains("none"), "{}", run.stdout);

    let run = signed_in()
        .run(&[
            "device",
            "screen-sharing",
            "status",
            DEVICE,
            "--hub",
            &hub.origin,
        ])
        .await;
    assert!(
        run.stdout.contains("SET") && run.stdout.contains("set by DAEMON"),
        "{}",
        run.stdout
    );
}
