//! K8 Section 4 `osUpdate` (R-905; AOS-026, AOS-034, AOS-046): the hub keeps the newest report of
//! an Anima OS daemon, serves it with the time until which the device is expected offline, and
//! keeps an update history.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DOCKER_HOST, Daemons, PVE_01, cpu_batch, pushing_now, refusal};

mod expected_offline;

const RELEASE: &str = "20261217033000";
const STAGED: &str = "20261218033000";

/// The stale time of MET-018, 30 seconds with no batch, and one second more: a device silent for
/// that long is stale.
const SILENT: TimeDelta = TimeDelta::seconds(31);

/// A batch of `device` at `at` from a daemon whose updater is `updater`, with `report`.
fn reported(device: &str, at: DateTime<Utc>, updater: &str, report: Option<Value>) -> Value {
    let mut batch = cpu_batch(device, at, 5.0);
    batch["daemonBuild"] = json!({ "versionKnown": false, "architecture": "x86_64",
        "updater": updater });
    if let Some(report) = report {
        batch["osUpdate"] = report;
    }
    batch
}

/// The report of Section 18.2, its restart deadline `deadline` (unix seconds) and its last result
/// `result` for the release `RELEASE`.
fn report(result: &str, deadline: Option<i64>) -> Value {
    let mut report = json!({
        "release": RELEASE, "staged": STAGED, "channel": "stable", "checkedAt": 1_797_478_200,
        "boot": "current", "hubConfirmed": false,
        "last": { "version": RELEASE, "result": result, "at": 1_797_391_800 },
        "unattended": { "enabled": true, "window": { "start": "03:00", "minutes": 120 },
            "waitingOn": ["session", "job", "session"] },
    });
    if let Some(deadline) = deadline {
        report["restart"] = json!({ "reason": "update", "deadline": deadline });
    }
    report
}

async fn device_report(daemons: &Daemons, device: &str) -> Value {
    let query = "query($id: ID!) { device(id: $id) { expectedOfflineUntil \
        osUpdate { release staged channel checkedAt boot hubConfirmed \
            last { version result at } unattended { enabled window { start minutes } waitingOn } \
            restart { reason deadline } } \
        osUpdateHistory { version result previous } } }";
    let answer: Value = daemons.operate(query, json!({ "id": device })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["device"].clone()
}

fn rfc3339(seconds: i64) -> String {
    DateTime::from_timestamp(seconds, 0).unwrap().to_rfc3339()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_046_the_report_is_served_and_the_device_is_expected_offline_until_its_deadline(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let deadline = (now + TimeDelta::minutes(15)).timestamp();
    let batch = reported(
        PVE_01,
        now,
        "anima_os",
        Some(report("current", Some(deadline))),
    );
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);

    // The device restarts: no batch comes for the stale time of MET-018.
    daemons.clock.advance(SILENT);
    let device = device_report(&daemons, PVE_01).await;
    assert_eq!(device["expectedOfflineUntil"], json!(rfc3339(deadline)));
    assert_eq!(
        device["osUpdate"],
        json!({ "release": RELEASE, "staged": STAGED, "channel": "STABLE",
            "checkedAt": rfc3339(1_797_478_200), "boot": "CURRENT", "hubConfirmed": false,
            "last": { "version": RELEASE, "result": "CURRENT", "at": rfc3339(1_797_391_800) },
            "unattended": { "enabled": true, "window": { "start": "03:00", "minutes": 120 },
                "waitingOn": ["SESSION", "JOB"] },
            "restart": { "reason": "UPDATE", "deadline": rfc3339(deadline) } }),
        "each hold kind once"
    );

    // NOT-010 waits only until the deadline: then the device is no longer expected offline.
    daemons.clock.advance(TimeDelta::minutes(16));
    let device = device_report(&daemons, PVE_01).await;
    assert_eq!(device["expectedOfflineUntil"], Value::Null);
    assert_eq!(
        device["osUpdate"]["restart"]["deadline"],
        json!(rfc3339(deadline))
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r_905_a_report_from_another_daemon_or_with_a_far_deadline_is_malformed(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let near = (now + TimeDelta::minutes(30)).timestamp();
    let far = near + 1;
    let cases = [
        (
            "a daemon that updates itself",
            reported(PVE_01, now, "unit", Some(report("current", None))),
        ),
        (
            "a daemon with no updater",
            reported(PVE_01, now, "none", Some(report("current", None))),
        ),
        (
            "a deadline after 30 minutes",
            reported(PVE_01, now, "anima_os", Some(report("current", Some(far)))),
        ),
    ];
    for (case, batch) in cases {
        assert_eq!(
            daemons.push(&token, &batch).await,
            (StatusCode::BAD_REQUEST, refusal("MALFORMED")),
            "{case}"
        );
    }
    let mut no_build = cpu_batch(PVE_01, now, 5.0);
    no_build["osUpdate"] = report("current", None);
    assert_eq!(
        daemons.push(&token, &no_build).await,
        (StatusCode::BAD_REQUEST, refusal("MALFORMED")),
        "a batch with no daemonBuild"
    );
    let mut path = report("current", None);
    path["release"] = json!("/nix/store/abc");
    let text = reported(PVE_01, now, "anima_os", Some(path));
    assert_eq!(
        daemons.push(&token, &text).await,
        (StatusCode::BAD_REQUEST, refusal("MALFORMED")),
        "device text in a release"
    );
    assert_eq!(
        device_report(&daemons, PVE_01).await["osUpdate"],
        Value::Null
    );

    let at_limit = reported(PVE_01, now, "anima_os", Some(report("current", Some(near))));
    assert_eq!(
        daemons.push(&token, &at_limit).await.0,
        StatusCode::NO_CONTENT
    );
    daemons.clock.advance(SILENT);
    assert_eq!(
        device_report(&daemons, PVE_01).await["expectedOfflineUntil"],
        json!(rfc3339(near))
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_034_a_changed_result_adds_one_history_entry_and_no_report_clears_the_report(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let mut at = now;
    for result in ["held", "held", "a_later_word", "rolled_back"] {
        let batch = reported(PVE_01, at, "anima_os", Some(report(result, None)));
        assert_eq!(
            daemons.push(&token, &batch).await.0,
            StatusCode::NO_CONTENT,
            "{result}"
        );
        daemons.clock.advance(TimeDelta::seconds(10));
        at += TimeDelta::seconds(10);
    }
    let mut updated = report("current", None);
    updated["release"] = json!(STAGED);
    updated["last"]["version"] = json!(STAGED);
    let batch = reported(PVE_01, at, "anima_os", Some(updated));
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    daemons.clock.advance(TimeDelta::seconds(10));
    at += TimeDelta::seconds(10);
    let device = device_report(&daemons, PVE_01).await;
    assert_eq!(device["osUpdate"]["last"]["result"], json!("CURRENT"));
    assert_eq!(
        device["osUpdateHistory"],
        json!([
            { "version": STAGED, "result": "CURRENT", "previous": RELEASE },
            { "version": RELEASE, "result": "ROLLED_BACK", "previous": null },
            { "version": RELEASE, "result": "FAILED", "previous": null },
            { "version": RELEASE, "result": "HELD", "previous": null },
        ]),
        "a repeated result is kept once; an unknown result reads as failed"
    );

    // The device fell back to an image whose daemon sends no report: no stale report stays.
    let older = reported(PVE_01, at, "anima_os", None);
    assert_eq!(daemons.push(&token, &older).await.0, StatusCode::NO_CONTENT);
    let device = device_report(&daemons, PVE_01).await;
    assert_eq!(device["osUpdate"], Value::Null);
    assert_eq!(device["expectedOfflineUntil"], Value::Null);
    assert_eq!(device["osUpdateHistory"].as_array().map(Vec::len), Some(4));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_034_the_fleet_lists_the_os_devices_with_the_oldest_release(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let fleet = "{ osUpdateFleet { releases oldestRelease devices { id osUpdate { release } } } }";
    let empty = daemons.operate(fleet, json!({})).await;
    assert_eq!(
        empty["data"]["osUpdateFleet"],
        json!({ "releases": 0, "oldestRelease": null, "devices": [] })
    );

    let first = daemons.token_for(PVE_01).await;
    let second = daemons.token_for(DOCKER_HOST).await;
    let batch = reported(PVE_01, now, "anima_os", Some(report("current", None)));
    assert_eq!(daemons.push(&first, &batch).await.0, StatusCode::NO_CONTENT);
    let mut newer = report("current", None);
    newer["release"] = json!(STAGED);
    let batch = reported(DOCKER_HOST, now, "anima_os", Some(newer));
    assert_eq!(
        daemons.push(&second, &batch).await.0,
        StatusCode::NO_CONTENT
    );

    let answer = daemons.operate(fleet, json!({})).await;
    let fleet_now = &answer["data"]["osUpdateFleet"];
    assert_eq!(fleet_now["releases"], json!(2));
    assert_eq!(fleet_now["oldestRelease"], json!(RELEASE));
    let devices = fleet_now["devices"].as_array().unwrap();
    assert_eq!(devices.len(), 2, "{answer}");

    // A new daemon token forgets the report of the daemon before it.
    daemons.token_for(DOCKER_HOST).await;
    let answer = daemons.operate(fleet, json!({})).await;
    let fleet_now = &answer["data"]["osUpdateFleet"];
    assert_eq!(fleet_now["releases"], json!(1));
    assert_eq!(fleet_now["oldestRelease"], Value::Null);
    assert_eq!(
        fleet_now["devices"],
        json!([{ "id": PVE_01, "osUpdate": { "release": RELEASE } }])
    );
}
