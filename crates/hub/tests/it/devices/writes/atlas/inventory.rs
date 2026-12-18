use super::{
    CLEAR, DOCKER_HOST, PVE_01, PgPool, TimeDelta, entry, json, schema_for, seed, snapshot,
    with_variables,
};
use std::collections::BTreeSet;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thousand_device_snapshot_and_batch_clear(pool: PgPool) {
    seed(&pool).await;
    sqlx::raw_sql(include_str!("fleet.sql"))
        .execute(&pool)
        .await
        .unwrap();
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 1000);
    assert!(rows.iter().all(|row| row["pinName"] == "Lab"));
    assert_eq!(
        rows.iter().filter(|row| row["inherited"] == true).count(),
        998
    );
    let ids: BTreeSet<_> = rows
        .iter()
        .map(|row| row["deviceId"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 1000);
    let saved = with_variables(&schema_for(&pool), CLEAR, json!({"ids":ids})).await;
    assert!(saved.errors.is_empty(), "{:?}", saved.errors);
    let updated = snapshot(&pool, TimeDelta::zero()).await;
    let updated = updated.as_array().unwrap();
    assert_eq!(updated.len(), 1000);
    let after: BTreeSet<_> = updated
        .iter()
        .map(|row| row["deviceId"].as_str().unwrap())
        .collect();
    assert_eq!(after, ids);
    assert!(
        updated
            .iter()
            .all(|row| row["pinName"].is_null() && row["locationStatus"] == "current")
    );
}

#[sqlx::test(migrations = false)]
async fn legacy_upgrade_preserves_pins_without_granting_consent(pool: PgPool) {
    use anima_hub::MIGRATIONS;
    use sqlx::migrate::Migrator;

    let legacy = Migrator {
        migrations: MIGRATIONS
            .iter()
            .filter(|m| m.version < 2238 || matches!(m.version, 3300 | 3301))
            .cloned()
            .collect::<Vec<_>>()
            .into(),
        ..Migrator::DEFAULT
    };
    legacy.run(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../../../../fixtures/devices.sql"))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(include_str!("legacy.sql"))
        .execute(&pool)
        .await
        .unwrap();
    MIGRATIONS.run(&pool).await.unwrap();

    let rows = snapshot(&pool, TimeDelta::zero()).await;
    let phone = entry(&rows, PVE_01);
    assert_eq!(phone["locationStatus"], "current");
    assert_eq!(phone["shareLocation"], false);
    assert_eq!(phone["source"], "system");
    assert_eq!(phone["latitude"], 53.35);
    let disabled = entry(&rows, DOCKER_HOST);
    assert_eq!(disabled["locationStatus"], "disabled");
    assert_eq!(disabled["pinName"], "Lab");
    assert!(disabled["latitude"].is_null());
    let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM devices.map_fixes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 1);
}
