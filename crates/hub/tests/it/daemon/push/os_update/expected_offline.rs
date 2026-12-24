//! AOS-046, MW-005, DEV-006 order 2 (R-905): a device is Expected offline only once no batch came
//! after its restart notice for the stale time of MET-018, and only until the deadline.

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Daemons, PVE_01, SILENT, device_report, pushing_now, report, reported, rfc3339};

/// MW-005, DEV-006 order 2, AOS-046: a daemon that renews its restart notice in each batch is
/// never Expected offline while it pushes, so it is never kept from Down.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn mw_005_a_device_that_renews_its_notice_in_each_batch_is_never_expected_offline(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let mut at = now;
    for batch_number in 1..=5 {
        let deadline = (at + TimeDelta::minutes(30)).timestamp();
        let batch = reported(
            PVE_01,
            at,
            "anima_os",
            Some(report("current", Some(deadline))),
        );
        assert_eq!(
            daemons.push(&token, &batch).await.0,
            StatusCode::NO_CONTENT,
            "batch {batch_number}"
        );
        let device = device_report(&daemons, PVE_01).await;
        assert_eq!(
            device["expectedOfflineUntil"],
            Value::Null,
            "right after batch {batch_number}"
        );
        assert_eq!(
            device["osUpdate"]["restart"]["deadline"],
            json!(rfc3339(deadline)),
            "the notice is kept and served in osUpdate"
        );
        daemons.clock.advance(TimeDelta::minutes(15));
        at += TimeDelta::minutes(15);
    }
}

/// AOS-046, MW-005, NOT-010: a device whose last batch had a notice and that then goes silent is
/// Expected offline from the stale time of MET-018 until the deadline, and not after it.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn aos_046_a_silent_device_is_expected_offline_after_the_stale_time_until_its_deadline(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let deadline = now + TimeDelta::minutes(10);
    let batch = reported(
        PVE_01,
        now,
        "anima_os",
        Some(report("current", Some(deadline.timestamp()))),
    );
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    let until = |device: Value| device["expectedOfflineUntil"].clone();

    daemons.clock.advance(TimeDelta::seconds(30));
    assert_eq!(
        until(device_report(&daemons, PVE_01).await),
        Value::Null,
        "30 seconds with no batch is not yet stale"
    );
    daemons.clock.advance(TimeDelta::seconds(1));
    assert_eq!(
        until(device_report(&daemons, PVE_01).await),
        json!(rfc3339(deadline.timestamp()))
    );
    daemons
        .clock
        .advance(deadline - now - SILENT - TimeDelta::seconds(1));
    assert_eq!(
        until(device_report(&daemons, PVE_01).await),
        json!(rfc3339(deadline.timestamp())),
        "one second before the deadline"
    );
    daemons.clock.advance(TimeDelta::seconds(1));
    assert_eq!(
        until(device_report(&daemons, PVE_01).await),
        Value::Null,
        "at the deadline the device takes its other status again"
    );
}
