//! What the operator does with the key of a device (K10 Section 15.7; R-750): confirm the
//! waiting key by its identifier, ask for a new key, and remove the keys. Each change has its
//! audit entry; an API key is refused (`tests/it/api_keys/refused.rs`).

use axum::http::StatusCode;
use daemon_core::device_key::Proof;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{keep, keyless, offered, since, state};
use crate::daemon::{
    batches::cpu_batch,
    harness::{Daemons, PVE_01, pushing_now},
};
use crate::hub::error;

const KEYS: &str = "query($id: ID!) { device(id: $id) { deviceKeys { keyId state } } }";
const CONFIRM: &str = "mutation($id: ID!, $key: String!) { \
    confirmDeviceKey(deviceId: $id, keyId: $key) { deviceKeys { keyId state } } }";
const ROTATE: &str = "mutation($id: ID!) { rotateDeviceKey(deviceId: $id) { id } }";
const REMOVE: &str =
    "mutation($id: ID!) { removeDeviceKey(deviceId: $id) { deviceKeys { keyId } } }";

async fn keys(daemons: &Daemons) -> Value {
    let answer = daemons.operate(KEYS, json!({ "id": PVE_01 })).await;
    answer["data"]["device"]["deviceKeys"].clone()
}

/// The action and change of each audit entry of the device's key.
async fn audited(pool: &PgPool) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT action, change FROM events.audit_log \
         WHERE target_type = 'device' AND target_id = $1 AND change ? 'deviceKeyId' ORDER BY at",
    )
    .bind(PVE_01)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_the_operator_confirms_the_waiting_key_by_its_identifier(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let (token, hub) = keyless(&daemons, PVE_01).await;
    since(&pool, &daemons, 1).await;
    let (answer, key) = offered(&daemons, &token, hub, false).await;
    assert_eq!(state(&answer), "waiting");
    let key_id = key.public().id().to_string();
    let other = daemon_core::device_key::FileKey::generate().unwrap();
    let other_id = other.public().id().to_string();

    let wrong = daemons
        .operate(CONFIRM, json!({ "id": PVE_01, "key": other_id }))
        .await;
    let waiting = keys(&daemons).await;
    let confirmed = daemons
        .operate(CONFIRM, json!({ "id": PVE_01, "key": key_id }))
        .await;

    assert_eq!(error(&wrong).1, "CONFLICT");
    assert_eq!(waiting, json!([{ "keyId": key_id, "state": "WAITING" }]));
    assert_eq!(
        confirmed["data"]["confirmDeviceKey"]["deviceKeys"],
        json!([{ "keyId": key_id, "state": "CONFIRMED" }]),
        "{confirmed}"
    );
    keep(&daemons, &token, (key, hub)).await;
    assert_eq!(daemons.renew(&token).await.0, StatusCode::OK);
    assert_eq!(
        audited(&pool).await,
        vec![("accept".to_owned(), json!({ "deviceKeyId": key_id }))]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_a_rotation_is_asked_in_each_push_until_a_renewal_brings_a_new_key(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let old = daemons.signers.of(&token).unwrap();

    let rotated = daemons.operate(ROTATE, json!({ "id": PVE_01 })).await;
    let (status, pushed) = daemons.push(&token, &cpu_batch(PVE_01, now, 5.0)).await;

    assert_eq!(
        rotated["data"]["rotateDeviceKey"]["id"], PVE_01,
        "{rotated}"
    );
    assert_eq!(status, StatusCode::OK, "{pushed}");
    let pushed: Value = serde_json::from_str(&pushed).unwrap();
    assert_eq!(pushed["rotateKey"], true);
    let proof = Proof::Renew {
        device: old.device,
        hub: old.hub,
    };
    let (key, offer) = crate::daemon::signer::offer(&proof);
    let next = super::renewed_with(&daemons, &token, &offer).await;
    keep(&daemons, &next, (key, old.hub)).await;
    let later = now + chrono::TimeDelta::seconds(10);
    let (status, _) = daemons.push(&next, &cpu_batch(PVE_01, later, 5.0)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(audited(&pool).await[0].0, "update");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_removed_keys_leave_nothing_to_rotate_and_are_audited_once(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    daemons.token_for(PVE_01).await;
    let key_id = keys(&daemons).await[0]["keyId"].clone();
    assert!(key_id.is_string());

    let removed = daemons.operate(REMOVE, json!({ "id": PVE_01 })).await;
    let again = daemons.operate(REMOVE, json!({ "id": PVE_01 })).await;
    let rotated = daemons.operate(ROTATE, json!({ "id": PVE_01 })).await;

    assert_eq!(
        removed["data"]["removeDeviceKey"]["deviceKeys"],
        json!([]),
        "{removed}"
    );
    assert_eq!(again["data"]["removeDeviceKey"]["deviceKeys"], json!([]));
    assert_eq!(error(&rotated).1, "NOT_FOUND");
    assert_eq!(
        audited(&pool).await,
        vec![("delete".to_owned(), json!({ "deviceKeyId": "all" }))]
    );
}
