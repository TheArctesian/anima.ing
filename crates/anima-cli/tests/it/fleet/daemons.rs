//! CMD-020, CMD-021, CMD-024, R-122, R-364.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

#[cfg(unix)]
mod install;

const TOKEN: &str = "login-token-for-daemon-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const CODE: &str = "enrol-code-0f3a9c71d2";

#[tokio::test]
async fn cmd_020_daemon_status_says_whether_the_daemon_is_reporting() {
    let hub = FakeHub::start().await;
    let device = |stale: bool| {
        data(
            json!({ "device": { "id": DEVICE, "name": "nas", "metricsSource": "DAEMON",
            "metricsStale": stale, "readings": { "at": "2026-11-13T09:00:00+00:00" } } }),
        )
    };
    hub.answer("DaemonStatus", device(false))
        .answer("DaemonStatus", device(true));
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE}"))
        .await;
    run.succeeds();
    assert!(
        run.stdout.contains("reporting") && run.stdout.contains("2026-11-13T09:00:00"),
        "{}",
        run.stdout
    );

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE}"))
        .await;
    run.prints(&["stale"]);

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE} --json"))
        .await;
    assert_eq!(run.json()["metricsSource"], "DAEMON");
}

#[tokio::test]
async fn r_122_daemon_status_gives_the_version_the_daemon_reported() {
    let hub = FakeHub::start().await;
    let device = |version: Value| {
        data(
            json!({ "device": { "id": DEVICE, "name": "nas", "metricsSource": "DAEMON",
            "metricsStale": false, "daemonVersion": version, "readings": null } }),
        )
    };
    hub.answer("DaemonStatus", device(json!("0.3.1")))
        .answer("DaemonStatus", device(Value::Null))
        .answer("DaemonStatus", device(json!("0.3.1")));
    let line = |stdout: &str| {
        stdout
            .lines()
            .find(|line| line.starts_with("Daemon version"))
            .map(str::to_owned)
    };
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE}"))
        .await;
    run.succeeds();
    assert!(
        line(&run.stdout).is_some_and(|line| line.ends_with("0.3.1")),
        "{}",
        run.stdout
    );

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE}"))
        .await;
    assert!(
        line(&run.stdout).is_some_and(|line| line.ends_with("not reported")),
        "a daemon older than R-122: {}",
        run.stdout
    );

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE} --json"))
        .await;
    assert_eq!(run.json()["daemonVersion"], "0.3.1");
}

fn built(version: &Value, build: &Value) -> Value {
    data(
        json!({ "device": { "id": DEVICE, "name": "nas", "metricsSource": "DAEMON",
        "metricsStale": false, "daemonVersion": version, "daemonBuild": build,
        "readings": null } }),
    )
}

/// Each row of `stdout` that starts with a name of `rows` ends with the value given beside it.
fn has_rows(stdout: &str, rows: &[(&str, &str)]) {
    for (name, value) in rows {
        let row = stdout.lines().find(|line| line.starts_with(name));
        assert!(
            row.is_some_and(|row| row.ends_with(value)),
            "{name} should end with {value}: {stdout}"
        );
    }
}

#[tokio::test]
async fn r_897_daemon_status_gives_the_build_and_how_the_program_is_replaced() {
    let hub = FakeHub::start().await;
    let commit = "2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8";
    let unknown = json!({ "versionKnown": false, "commit": null, "architecture": "x86_64",
        "updater": "NONE" });
    let image = json!({ "versionKnown": true, "commit": commit, "architecture": "aarch64",
        "updater": "ANIMA_OS" });
    let unit = json!({ "versionKnown": true, "commit": commit, "architecture": "x86_64",
        "updater": "UNIT" });
    hub.answer("DaemonStatus", built(&Value::Null, &unknown))
        .answer("DaemonStatus", built(&json!("0.8.26"), &image))
        .answer("DaemonStatus", built(&json!("0.8.26"), &unit));
    let status = format!("daemon status {DEVICE}");

    let run = hub.operator(TOKEN).run(&status).await;
    run.succeeds();
    has_rows(
        &run.stdout,
        &[
            ("Daemon version", "unknown: built with no release version"),
            ("Daemon commit", "unknown"),
            ("Daemon architecture", "x86_64"),
            ("Daemon updates", "Needs a manual installation"),
        ],
    );

    let run = hub.operator(TOKEN).run(&status).await;
    has_rows(
        &run.stdout,
        &[
            ("Daemon version", "0.8.26"),
            ("Daemon commit", commit),
            ("Daemon architecture", "aarch64"),
            ("Daemon updates", "Updated with Anima OS"),
        ],
    );

    let run = hub.operator(TOKEN).run(&format!("{status} --json")).await;
    assert_eq!(run.json()["daemonBuild"]["updater"], "UNIT");
    assert_eq!(run.json()["daemonBuild"]["commit"], commit);
}

#[tokio::test]
async fn met_012_daemon_enrol_prints_the_one_time_code_and_its_expiry() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DaemonEnrol",
        data(json!({ "enrolDaemon": { "code": CODE, "expiresAt": "2026-11-13T09:15:00+00:00" } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon enrol {DEVICE}"))
        .await;
    run.succeeds();
    assert_eq!(run.stdout, format!("{CODE}\n"), "the code alone on stdout");
    run.says("2026-11-13T09:15:00");
    run.says("shown one time");
    assert!(
        !run.stderr.contains(CODE),
        "the code is printed once, on standard output"
    );
    assert_eq!(hub.sent("DaemonEnrol")["deviceId"], DEVICE);

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon enrol {DEVICE} --json"))
        .await;
    assert_eq!(run.json()["code"], CODE);
    assert_eq!(run.json()["expiresAt"], "2026-11-13T09:15:00+00:00");
}

#[tokio::test]
async fn cmd_021_an_api_key_cannot_enrol_a_daemon() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DaemonEnrol",
        refusal("FORBIDDEN", "Only a login token may do this."),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon enrol {DEVICE}"))
        .await;
    run.exits(5);
    run.assert_never_shows(CODE);
}

#[tokio::test]
async fn cmd_024_daemon_revoke_needs_yes_and_prints_the_stale_source() {
    let hub = FakeHub::start().await;
    hub.answer(
        "DaemonRevoke",
        data(json!({ "revokeDaemonToken": { "id": DEVICE, "name": "nas",
            "metricsSource": "DAEMON", "metricsStale": true } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon revoke {DEVICE}"))
        .await;
    run.exits(2);
    assert_eq!(hub.operations(), Vec::<String>::new());

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon revoke {DEVICE} --yes"))
        .await;
    run.succeeds();
    assert!(
        run.stdout.contains("DAEMON") && run.stdout.contains("yes"),
        "{}",
        run.stdout
    );
    assert_eq!(hub.sent("DaemonRevoke")["deviceId"], DEVICE);
}

#[tokio::test]
async fn r_new_daemonneed_daemon_need_sets_and_clears_what_the_daemon_waits_for() {
    let hub = FakeHub::start().await;
    let answer = |need: Value| {
        data(json!({ "setDaemonNeed": { "id": DEVICE, "name": "nas", "daemonNeed": need } }))
    };
    hub.answer("DaemonNeedSet", answer(json!("KEYCHAIN")))
        .answer("DaemonNeedSet", answer(Value::Null));
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon need {DEVICE} keychain"))
        .await;
    run.succeeds();
    run.prints(&["Keychain"]);
    assert_eq!(hub.sent("DaemonNeedSet")["need"], "KEYCHAIN");

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon need {DEVICE} none --json"))
        .await;
    run.succeeds();
    assert_eq!(run.json()["daemonNeed"], Value::Null);
}

#[tokio::test]
async fn w7_daemon_key_confirm_needs_yes_and_sends_the_compared_key_identifier() {
    let hub = FakeHub::start().await;
    let key = "kT3w0b1Zq9mQ2nV8xY4cE7rH6uJ5sA1dF0gL3pO9iK2";
    hub.answer(
        "DaemonKeyConfirm",
        data(
            json!({ "confirmDeviceKey": { "id": DEVICE, "name": "nas", "deviceKeys": [
            { "keyId": key, "kind": "FILE", "state": "CONFIRMED", "acceptedOnFirstUse": false,
              "addedAt": "2026-12-05T09:00:00+00:00", "address": "100.64.0.7",
              "confirmedAt": "2026-12-05T09:05:00+00:00", "lastSignedAt": null } ] } }),
        ),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon key confirm {DEVICE} {key}"))
        .await;
    run.exits(2);
    assert_eq!(hub.operations(), Vec::<String>::new());

    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon key confirm {DEVICE} {key} --yes"))
        .await;
    run.succeeds();
    assert!(
        run.stdout.contains(key) && run.stdout.contains("confirmed"),
        "{}",
        run.stdout
    );
    let sent = hub.sent("DaemonKeyConfirm");
    assert_eq!(
        (sent["deviceId"].clone(), sent["keyId"].clone()),
        (json!(DEVICE), json!(key))
    );
}

#[tokio::test]
async fn r_790_daemon_status_on_a_hub_older_than_r_897_gives_no_build() {
    let hub = FakeHub::start().await;
    let unknown = json!({ "message": "Unknown field \"daemonBuild\" on type \"Device\".",
        "locations": [{ "line": 9, "column": 5 }] });
    hub.answer("DaemonStatus", json!({ "data": null, "errors": [unknown] }))
        .answer(
            "LegacyDaemonStatus",
            data(
                json!({ "device": { "id": DEVICE, "name": "nas", "metricsSource": "DAEMON",
                "metricsStale": false, "daemonVersion": "0.3.1",
                "readings": { "at": "2026-11-13T09:00:00+00:00" } } }),
            ),
        );
    let run = hub
        .operator(TOKEN)
        .run(&format!("daemon status {DEVICE} --json"))
        .await;
    run.succeeds();
    let json = run.json();
    assert_eq!(
        (json["daemonVersion"].clone(), json["daemonBuild"].clone()),
        (json!("0.3.1"), Value::Null)
    );
    let seen = hub.seen();
    assert_eq!(seen.len(), 2);
    assert!(seen[0].query.contains("daemonBuild") && !seen[1].query.contains("daemonBuild"));
}
