//! Signed K8 batches across opt-in, replay and a failed location savepoint.
use super::*;
use chrono::DurationRound as _;
use daemon_core::device_key::HEADER;
use serde_json::json;
use tower::ServiceExt as _;

async fn deliver(
    db: &PgPool,
    key: &Keyed,
    now: DateTime<Utc>,
    (fix, network): (Value, Value),
) -> Value {
    let path = "/daemon/v1/push";
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    let body = json!({
        "device":pve(),"series":[{"kind":"cpu_percent"}],
        "points":[{"at":at,"mean":[4.0]}],
        "locationNetwork":network,
        "location":{"at":now,"fix":fix}
    })
    .to_string();
    let request = Request::post(path)
        .header("authorization", format!("Bearer {}", key.token.expose()))
        .header(HEADER, key.header(path, body.as_bytes(), now))
        .header("content-type", "application/json")
        .header("x-anima-estimate", "1")
        .header("x-anima-location-network", "1")
        .extension(ClientAddr("100.64.0.7".parse().unwrap()))
        .body(Body::from(body))
        .unwrap();
    let response = daemon_router_within(
        db.clone(),
        Bus::new(16),
        Arc::new(FixedClock(now)),
        Deadlines::HUB,
    )
    .oneshot(request)
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), 65536)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

async fn eligible(db: &PgPool) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT FROM devices.map_reporting r JOIN devices.map_network n USING(device_id)
        WHERE r.device_id=$1 AND n.token IS NOT NULL AND r.signed_fix_at IS NOT NULL AND r.share_location)")
        .bind(pve()).fetch_one(db).await.unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn device_map_signed_grants_replay_and_failed_withdrawal(db: PgPool) {
    let now = database_now(&db).await;
    let key = keyed(&db, pve(), now, 41).await;
    let fix = json!({"latitude":10.0,"longitude":20.0,"accuracy":18.0,"source":"gps"});
    let network = json!({"at":now,"token":vec![29u8;32]});
    let first = deliver(&db, &key, now, (fix.clone(), network.clone())).await;
    assert_eq!(first["locationEnabled"], true);
    assert!(first["locationSharing"].is_null());
    assert_eq!(first["locationScope"].as_array().map(Vec::len), Some(32));
    assert!(!eligible(&db).await);
    sqlx::query(
        "UPDATE devices.map_reporting SET share_location=true,share_since=$2 WHERE device_id=$1",
    )
    .bind(pve())
    .bind(now)
    .execute(&db)
    .await
    .unwrap();
    let replay = deliver(&db, &key, now, (fix.clone(), network.clone())).await;
    assert_eq!(replay["locationSharing"], true);
    assert!(!eligible(&db).await);
    let later = now + TimeDelta::seconds(10);
    deliver(&db, &key, later, (fix, Value::Null)).await;
    assert!(eligible(&db).await);
    let delayed = json!({"at":now+TimeDelta::seconds(5),"token":null});
    let repeat = json!({"latitude":10.0,"longitude":20.0,"accuracy":18.0,"source":"gps"});
    deliver(&db, &key, later, (repeat.clone(), delayed)).await;
    assert!(
        !eligible(&db).await,
        "a newer fix cannot suppress network loss"
    );
    deliver(&db, &key, later, (repeat, network)).await;
    assert!(!eligible(&db).await, "a stale network cannot undo loss");
    sqlx::query("ALTER TABLE devices.map_fixes ADD CONSTRAINT simulate_failure CHECK (latitude IS NOT NULL)")
        .execute(&db).await.unwrap();
    let withdrawn = later + TimeDelta::seconds(10);
    let retry = deliver(&db, &key, withdrawn, (Value::Null, Value::Null)).await;
    assert_eq!(retry["retryLocation"], true);
    assert!(!eligible(&db).await);
    sqlx::query("ALTER TABLE devices.map_fixes DROP CONSTRAINT simulate_failure")
        .execute(&db)
        .await
        .unwrap();
    let saved = deliver(&db, &key, withdrawn, (Value::Null, Value::Null)).await;
    assert!(saved["retryLocation"].is_null());
    assert!(saved["locationSharing"].is_null());
    assert!(!eligible(&db).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn device_map_late_consent_and_withdrawal_barriers(db: PgPool) {
    let now = database_now(&db).await;
    let key = keyed(&db, pve(), now, 42).await;
    let fix = json!({"latitude":10.0,"longitude":20.0,"accuracy":18.0,"source":"gps"});
    let network = json!({"at":now,"token":vec![1u8;32]});
    deliver(&db, &key, now, (fix.clone(), network.clone())).await;
    sqlx::query(
        "UPDATE devices.map_reporting SET share_location=true,share_since=$2 WHERE device_id=$1",
    )
    .bind(pve())
    .bind(now + TimeDelta::seconds(4))
    .execute(&db)
    .await
    .unwrap();
    deliver(
        &db,
        &key,
        now + TimeDelta::seconds(2),
        (fix.clone(), Value::Null),
    )
    .await;
    assert!(!eligible(&db).await);
    let later = now + TimeDelta::seconds(10);
    deliver(&db, &key, later, (fix.clone(), Value::Null)).await;
    assert!(eligible(&db).await);
    deliver(
        &db,
        &key,
        now + TimeDelta::seconds(5),
        (Value::Null, Value::Null),
    )
    .await;
    deliver(&db, &key, later, (fix, network)).await;
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM devices.map_network WHERE device_id=$1")
            .bind(pve())
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(count, 0);
    assert!(!eligible(&db).await);
}
