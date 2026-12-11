//! `setUpScreenSharing`, `Device.screenSharingSetup` and `VncSettings.credentialSource`
//! (LVS-001, LVS-005, LVS-006, R-483).

use anima_hub::fleet::credentials::PasswordKind;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{MAC_OFFICE_1, PVE_01, passwords::store_pw};
use crate::devices::harness::{error_json, now, schema_for, validation_fields, with_variables};

macro_rules! fixture_test {
    ($(async fn $name:ident($pool:ident: PgPool) $body:block)+) => {$(
        #[sqlx::test(
            migrator = "anima_hub::MIGRATIONS",
            fixtures(path = "../../../fixtures", scripts("devices"))
        )]
        async fn $name($pool: PgPool) $body
    )+};
}

const SET_UP: &str = "mutation($id: ID!) {
    setUpScreenSharing(deviceId: $id) { state requestedAt finishedAt message } }";
const READ: &str = "query($id: ID!) { device(id: $id) {
    screenSharingSetup { state } vnc { enabled port username credentialSource } } }";

/// A daemon token row for the device that holds past the test clock (K8 Section 3).
async fn enrol_daemon(pool: &PgPool, id: &str, seed: u8) {
    sqlx::query(
        "INSERT INTO metrics.daemons (device_id, token_sha256, expires_at) VALUES ($1::uuid, $2, $3)",
    )
    .bind(id)
    .bind(vec![seed; 32])
    .bind(now() + chrono::TimeDelta::days(30))
    .execute(pool)
    .await
    .unwrap();
}

async fn set_up(pool: &PgPool, id: &str) -> async_graphql::Response {
    with_variables(&schema_for(pool), SET_UP, json!({ "id": id })).await
}

async fn read(pool: &PgPool, id: &str) -> Value {
    let response = with_variables(&schema_for(pool), READ, json!({ "id": id })).await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    response.data.into_json().unwrap()["device"].clone()
}

async fn pending_requests(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM devices.screen_sharing_setups WHERE state = 'pending'")
        .fetch_one(pool)
        .await
        .unwrap()
}

fixture_test! {
    async fn lvs_001_the_setup_turns_vnc_on_with_no_user_name_and_waits_for_the_daemon(pool: PgPool) {
        enrol_daemon(&pool, PVE_01, 1).await;
        sqlx::query("UPDATE devices.vnc_settings SET username = 'okita', port = 5901 WHERE device_id = $1::uuid")
            .bind(PVE_01)
            .execute(&pool)
            .await
            .unwrap();
        let response = set_up(&pool, PVE_01).await;
        assert!(response.errors.is_empty(), "{:?}", response.errors);
        let setup = &response.data.into_json().unwrap()["setUpScreenSharing"];
        assert_eq!(setup["state"], "PENDING");
        assert_eq!(setup["finishedAt"], Value::Null);
        let device = read(&pool, PVE_01).await;
        assert_eq!(device["screenSharingSetup"]["state"], "PENDING");
        assert_eq!(
            device["vnc"],
            json!({ "enabled": true, "port": 5900, "username": null, "credentialSource": null })
        );
    }

    async fn lvs_006_a_second_setup_replaces_the_first_request(pool: PgPool) {
        enrol_daemon(&pool, PVE_01, 1).await;
        for _ in 0..2 {
            let response = set_up(&pool, PVE_01).await;
            assert!(response.errors.is_empty(), "{:?}", response.errors);
        }
        assert_eq!(pending_requests(&pool).await, 1);
    }

    async fn lvs_001_a_device_that_is_not_linux_or_has_no_daemon_is_a_validation_error(pool: PgPool) {
        enrol_daemon(&pool, MAC_OFFICE_1, 2).await;
        for id in [MAC_OFFICE_1, PVE_01] {
            let error = error_json(&set_up(&pool, id).await);
            assert_eq!(validation_fields(&error), ["deviceId"], "{id}");
        }
        assert_eq!(pending_requests(&pool).await, 0);
        assert_eq!(read(&pool, PVE_01).await["screenSharingSetup"], Value::Null);
    }

    async fn lvs_001_an_expired_daemon_token_is_no_enrolled_daemon(pool: PgPool) {
        sqlx::query(
            "INSERT INTO metrics.daemons (device_id, token_sha256, expires_at) VALUES ($1::uuid, $2, $3)",
        )
        .bind(PVE_01)
        .bind(vec![3_u8; 32])
        .bind(now() - chrono::TimeDelta::seconds(1))
        .execute(&pool)
        .await
        .unwrap();
        let error = error_json(&set_up(&pool, PVE_01).await);
        assert_eq!(validation_fields(&error), ["deviceId"]);
    }

    async fn lvs_005_a_typed_vnc_password_has_the_source_operator(pool: PgPool) {
        store_pw(&pool, PVE_01, PasswordKind::Vnc, "typed-by-hand").await;
        assert_eq!(read(&pool, PVE_01).await["vnc"]["credentialSource"], "OPERATOR");
    }
}
