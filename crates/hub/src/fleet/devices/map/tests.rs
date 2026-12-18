use super::{DeviceId, LocationReport, PgPool, TimeDelta, expire, record, resolution};
use daemon_core::wire::{LocationFix, LocationSource};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn withdrawal_outlives_cleanup_and_replay_cannot_restore_sharing(pool: PgPool) {
    let id: DeviceId = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    let at = "2026-11-04T09:00:00Z".parse().unwrap();
    sqlx::query("INSERT INTO metrics.daemons (device_id,token_sha256,expires_at) VALUES ($1,$2,now()+interval '1 day')")
        .bind(id).bind(vec![41_u8;32]).execute(&pool).await.unwrap();
    let report = LocationReport {
        at,
        fix: Some(LocationFix {
            source: LocationSource::Gps,
            latitude: 42.,
            longitude: 10.,
            accuracy: 25.,
        }),
    };
    let mut db = pool.acquire().await.unwrap();
    record(&mut db, id, &report, true).await.unwrap();
    sqlx::query("UPDATE devices.map_reporting SET share_location=true WHERE device_id=$1")
        .bind(id)
        .execute(&mut *db)
        .await
        .unwrap();
    record(&mut db, id, &report, true).await.unwrap();
    let eligible: bool = sqlx::query_scalar(
        "SELECT signed_fix_at IS NOT NULL FROM devices.map_reporting WHERE device_id=$1",
    )
    .bind(id)
    .fetch_one(&mut *db)
    .await
    .unwrap();
    assert!(!eligible, "A replay cannot donate a pre-consent fix");
    let later = at + TimeDelta::minutes(5);
    expire(&pool, later).await.unwrap();
    let entries = resolution::entries(&mut db, later, None).await.unwrap();
    assert_eq!(entries[0].location_status, "last-known");
    assert!(entries[0].share_location);
    let withdrawal = LocationReport {
        at: later,
        fix: None,
    };
    record(&mut db, id, &withdrawal, true).await.unwrap();
    let cleanup = later + TimeDelta::minutes(5);
    expire(&pool, cleanup).await.unwrap();
    for observed in [at, later] {
        let replay = LocationReport {
            at: observed,
            ..report
        };
        record(&mut db, id, &replay, true).await.unwrap();
        let entries = resolution::entries(&mut db, cleanup, None).await.unwrap();
        assert_eq!(entries[0].location_status, "withdrawn");
        assert!(entries[0].latitude.is_none());
        assert!(!entries[0].share_location);
    }
    let renewed = LocationReport {
        at: cleanup,
        ..report
    };
    record(&mut db, id, &renewed, true).await.unwrap();
    let entries = resolution::entries(&mut db, cleanup, None).await.unwrap();
    assert_eq!(entries[0].location_status, "current");
    assert!(!entries[0].share_location);
    let cutoff = cleanup + TimeDelta::days(7);
    let entries = resolution::entries(&mut db, cutoff, None).await.unwrap();
    assert!(entries[0].latitude.is_none());
}
