//! The trust face sessions call: host keys (Q2-05).

use sqlx::PgPool;

use super::{ED25519, ED25519_FINGERPRINT, ED25519_KEY, PVE_01, add_operator, now, put_host_key};
use anima_hub::{
    fleet::trust::{self, Error},
    ids::DeviceId,
};

fn device(id: &str) -> DeviceId {
    id.parse().unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn sec_006_host_key_is_none_until_one_is_accepted(pool: PgPool) {
    add_operator(&pool).await;
    assert!(
        trust::host_key(&pool, device(PVE_01))
            .await
            .unwrap()
            .is_none()
    );

    put_host_key(&pool, PVE_01, ED25519_KEY).await.unwrap();
    let key = trust::host_key(&pool, device(PVE_01))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(key.public_key.algorithm(), "ssh-ed25519");
    assert_eq!(key.public_key.fingerprint().as_str(), ED25519_FINGERPRINT);
    assert_eq!(key.public_key.to_base64(), ED25519);
    assert_eq!(key.first_seen_at, now());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn sec_007_a_stored_key_whose_algorithm_differs_from_the_blob_is_an_error(pool: PgPool) {
    add_operator(&pool).await;
    // The table checks the name's shape only; the hub checks it names the key's algorithm.
    put_host_key(&pool, PVE_01, ("ssh-rsa", ED25519, ED25519_FINGERPRINT))
        .await
        .unwrap();
    let error = trust::host_key(&pool, device(PVE_01)).await.unwrap_err();
    assert!(matches!(error, Error::Database(_)));
    assert_eq!(error.to_string(), "database error");
}
