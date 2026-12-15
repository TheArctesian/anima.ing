use chrono::{DurationRound as _, TimeDelta};
use serde_json::json;
use sqlx::PgPool;

use super::{STORED_KEYLESS, database_now, enrolled_pve, push, pve};
use crate::fleet::devices;

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn dev_016_daemon_reports_update_the_distribution_and_unusable_values_keep_it(pool: PgPool) {
    let id = pve();
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 42).await;
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    let mut batch = json!({
        "device": id, "series": [{"kind":"cpu_percent"}],
        "points": [{"at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [1.0]}]
    });
    assert_eq!(devices::get(&pool, id).await.unwrap().distribution, None);

    for (reported, expected) in [
        (Some("omarchy"), "omarchy"),
        (Some("Pop!_OS"), "omarchy"),
        (None, "omarchy"),
        (Some("pop"), "pop"),
    ] {
        if let Some(reported) = reported {
            batch["distribution"] = json!(reported);
        } else {
            batch.as_object_mut().unwrap().remove("distribution");
        }
        assert_eq!(push(&pool, now, &token, &batch).await, STORED_KEYLESS);
        let stored = devices::get(&pool, id).await.unwrap();
        assert_eq!(
            stored
                .distribution
                .as_ref()
                .map(devices::Distribution::as_str),
            Some(expected)
        );
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn device_map_reports_are_bound_to_enrolment_and_expire(pool: PgPool) {
    let id = pve();
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 42).await;
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    let mut batch = json!({
        "device": id, "series": [{"kind":"cpu_percent"}],
        "points": [{"at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [1.0]}],
        "location":{"at":now,"fix":{"latitude":53.35,"longitude":-6.26,"accuracy":12.0}}
    });
    let read = || {
        sqlx::query_scalar::<_, Option<f64>>(
            "SELECT latitude FROM devices.map_fixes WHERE device_id=$1",
        )
        .bind(id)
        .fetch_optional(&pool)
    };
    batch["device"] = json!(uuid::Uuid::nil());
    assert_ne!(push(&pool, now, &token, &batch).await, STORED_KEYLESS);
    assert_eq!(read().await.unwrap(), None);
    batch["device"] = json!(id);
    assert_eq!(push(&pool, now, &token, &batch).await, STORED_KEYLESS);
    assert_eq!(read().await.unwrap(), Some(Some(53.35)));
    batch["location"]["at"] = json!(now - TimeDelta::seconds(2));
    batch["location"]["fix"]["latitude"] = json!(40.0);
    assert_eq!(push(&pool, now, &token, &batch).await, STORED_KEYLESS);
    assert_eq!(read().await.unwrap(), Some(Some(53.35)));
    batch["location"] = json!({"at":now+TimeDelta::seconds(1),"fix":null});
    assert_eq!(push(&pool, now, &token, &batch).await, STORED_KEYLESS);
    assert_eq!(read().await.unwrap(), Some(None));
    devices::map::expire(&pool, now + TimeDelta::minutes(6))
        .await
        .unwrap();
    assert_eq!(read().await.unwrap(), None);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn device_map_auto_check_in(pool: PgPool) {
    use super::{Arc, Body, Bus, ClientAddr, Deadlines, FixedClock, Request, daemon_router_within};
    use tower::ServiceExt as _;
    let id = pve();
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 42).await;
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    let mut batch = json!({
        "device": id, "series": [{"kind":"cpu_percent"}],
        "points": [{"at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [1.0]}]
    });
    for (expected, stored) in [(true, false), (false, true), (false, false)] {
        let router = daemon_router_within(
            pool.clone(),
            Bus::new(16),
            Arc::new(FixedClock(now)),
            Deadlines::HUB,
        );
        let request = Request::post("/daemon/v1/push")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", token.expose()))
            .header("x-anima-estimate", "1")
            .extension(ClientAddr("100.64.0.7".parse().unwrap()))
            .body(Body::from(batch.to_string()))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        let bytes = axum::body::to_bytes(response.into_body(), 65536)
            .await
            .unwrap();
        let data: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["requestEstimate"], expected);
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT FROM devices.map_fixes WHERE device_id=$1)")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(exists, stored);
        if expected {
            batch["location"] = json!({"at":now,"fix":{"source":"network","latitude":35.0,"longitude":55.0,"accuracy":100_000.0}});
        } else {
            sqlx::query("INSERT INTO devices.map_opt_out VALUES ($1) ON CONFLICT DO NOTHING")
                .bind(id)
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query("DELETE FROM devices.map_fixes WHERE device_id=$1")
                .bind(id)
                .execute(&pool)
                .await
                .unwrap();
        }
    }
}
