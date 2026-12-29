//! K8 Section 4 `machineCheck` (AOS-048, R-NEW-machinecheck): the hub keeps the newest checks of an
//! Anima OS device and serves them with words of its own.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Daemons, PVE_01, cpu_batch, pushing_now, refusal};

fn reported(at: DateTime<Utc>, updater: &str, checks: Option<Value>) -> Value {
    let mut batch = cpu_batch(PVE_01, at, 5.0);
    batch["daemonBuild"] = json!({ "versionKnown": false, "architecture": "x86_64",
        "updater": updater });
    if let Some(checks) = checks {
        batch["machineCheck"] = json!({ "checkedAt": at.timestamp(), "checks": checks });
    }
    batch
}

async fn served(daemons: &Daemons) -> Value {
    let query = "query($id: ID!) { device(id: $id) { machineCheck { checkedAt outOfDate \
        checks { id title state help } } } }";
    let answer: Value = daemons.operate(query, json!({ "id": PVE_01 })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["device"]["machineCheck"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_048_the_checks_are_served_until_they_are_old_and_hold_no_text_of_the_device(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let checks = json!([
        { "id": "os.docker", "state": "problem", "reason": "secret-host" },
        { "id": "os.disk", "state": "ok" },
        { "id": "secret-host", "state": "ok" },
    ]);
    let batch = reported(now, "anima_os", Some(checks));
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    let report = served(&daemons).await;
    assert_eq!(
        report,
        json!({ "checkedAt": DateTime::from_timestamp(now.timestamp(), 0).unwrap().to_rfc3339(), "outOfDate": false, "checks": [
            { "id": "os.docker", "title": "Docker", "state": "PROBLEM",
                "help": "https://www.anima.ing/support#os-docker" },
            { "id": "os.disk", "title": "Disk", "state": "OK",
                "help": "https://www.anima.ing/support#os-disk" },
            { "id": "unknown", "title": "Checks that this hub does not know", "state": "UNKNOWN",
                "help": null },
        ] })
    );
    let kept: String = sqlx::query_scalar("select checks::text from machine_checks.reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!kept.contains("secret-host"), "{kept}");

    daemons.clock.advance(TimeDelta::minutes(31));
    let report = served(&daemons).await;
    assert_eq!(report["outOfDate"], json!(true));
    for check in report["checks"].as_array().unwrap() {
        assert_eq!(check["state"], "OUT_OF_DATE", "{report}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_048_a_batch_with_no_checks_or_a_new_token_clears_them(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let checks = json!([{ "id": "os.disk", "state": "ok" }]);
    let push = |at, checks| reported(at, "anima_os", checks);
    let later = |seconds| now + TimeDelta::seconds(seconds);
    daemons.push(&token, &push(now, Some(checks.clone()))).await;
    assert!(served(&daemons).await.is_object());
    // The machine went back to an image that sends no checks.
    daemons.clock.advance(TimeDelta::seconds(10));
    daemons.push(&token, &push(later(10), None)).await;
    assert_eq!(served(&daemons).await, Value::Null);

    daemons.clock.advance(TimeDelta::seconds(10));
    daemons.push(&token, &push(later(20), Some(checks))).await;
    assert!(served(&daemons).await.is_object());
    daemons.token_for(PVE_01).await;
    assert_eq!(served(&daemons).await, Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn aos_048_checks_from_another_daemon_are_malformed(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let checks = json!([{ "id": "os.disk", "state": "ok" }]);
    assert_eq!(
        daemons
            .push(&token, &reported(now, "unit", Some(checks)))
            .await,
        (StatusCode::BAD_REQUEST, refusal("MALFORMED"))
    );
    assert_eq!(served(&daemons).await, Value::Null);
}
