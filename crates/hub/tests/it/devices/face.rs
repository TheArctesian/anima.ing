//! The public face of `devices` (K3) against the K6 rows.

use anima_hub::fleet::devices::{self, Error, Missing, OperatingSystem};
use anima_hub::ids::DeviceId;
use sqlx::PgPool;

fn id(text: &str) -> DeviceId {
    text.parse().unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn k3_get_of_an_unknown_id_is_not_found(pool: PgPool) {
    let missing = id("0190a000-0000-7000-8002-0000000000f1");
    let error = devices::get(&pool, missing).await.unwrap_err();
    assert!(matches!(error, Error::NotFound(Missing::Device(found)) if found == missing));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn k3_list_returns_all_devices_in_name_byte_order(pool: PgPool) {
    let all = devices::list(&pool).await.unwrap();
    let names: Vec<_> = all.iter().map(|device| device.name.as_str()).collect();
    assert_eq!(names.len(), 13);
    let mut sorted = names.clone();
    sorted.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    assert_eq!(names, sorted);
    assert!(all.iter().all(|device| device.ssh.port == 22));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn k3_in_maintenance_is_true_only_for_jellyfin(pool: PgPool) {
    assert!(
        devices::in_maintenance(&pool, id(super::JELLYFIN))
            .await
            .unwrap()
    );
    assert!(
        !devices::in_maintenance(&pool, id(super::PVE_01))
            .await
            .unwrap()
    );
    let missing = id("0190a000-0000-7000-8002-0000000000f1");
    assert!(matches!(
        devices::in_maintenance(&pool, missing).await,
        Err(Error::NotFound(_))
    ));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn dev_025_a_detected_os_is_written_only_over_other(pool: PgPool) {
    let chosen = id(super::PVE_01);
    let written = devices::record_detected_os(&pool, chosen, OperatingSystem::Macos)
        .await
        .unwrap();
    assert!(!written, "the operator's Linux stays");
    let kept = devices::get(&pool, chosen).await.unwrap();
    assert_eq!(kept.os, OperatingSystem::Linux);

    let detected = id(super::DOCKER_HOST);
    sqlx::query("update devices.devices set os = 'other' where id = $1")
        .bind(detected)
        .execute(&pool)
        .await
        .unwrap();
    let before = devices::get(&pool, detected).await.unwrap();
    let written = devices::record_detected_os(&pool, detected, OperatingSystem::Macos)
        .await
        .unwrap();
    assert!(written);
    let after = devices::get(&pool, detected).await.unwrap();
    assert_eq!(after.os, OperatingSystem::Macos);
    assert_eq!(
        after.updated_at, before.updated_at,
        "not the operator's edit"
    );

    let again = devices::record_detected_os(&pool, detected, OperatingSystem::Linux)
        .await
        .unwrap();
    assert!(!again, "a detected system is not detected over");
}
