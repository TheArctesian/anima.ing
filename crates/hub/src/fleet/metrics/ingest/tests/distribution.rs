use axum::http::StatusCode;
use chrono::{DurationRound as _, TimeDelta};
use serde_json::json;
use sqlx::PgPool;

use super::{database_now, enrolled_pve, push, pve};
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
        assert_eq!(
            push(&pool, now, &token, &batch).await,
            StatusCode::NO_CONTENT
        );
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
