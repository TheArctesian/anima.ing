//! K8 Section 5, MET-013.

use chrono::TimeDelta;
use daemon_core::wire::DaemonToken;
use sqlx::PgPool;

use super::{database_now, enrolled_pve, keyed, pve, renewed, token_hashes};
use crate::fleet::metrics::ingest::{
    TOKEN_LIFETIME, device_key,
    renewal::{Renewal, renew},
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn met_013_a_token_at_its_expiry_renews_nothing(pool: PgPool) {
    let now = database_now(&pool).await;
    let current = enrolled_pve(&pool, now, 7).await;
    let expiry = now + TOKEN_LIFETIME;

    let late = renewed(&pool, (&current, DaemonToken::from_random([8; 32])), expiry).await;
    assert!(late.is_none());
    assert_eq!(token_hashes(&pool).await.1, None);

    let in_time = expiry - TimeDelta::seconds(1);
    let renewed = renewed(
        &pool,
        (&current, DaemonToken::from_random([9; 32])),
        in_time,
    )
    .await;
    let renewed = renewed.unwrap();
    assert_eq!(renewed.expires_at, in_time + TOKEN_LIFETIME);
    assert!(token_hashes(&pool).await.1.is_some());
}

/// A person removes the key after the hub checked the signature of a renewal and before its
/// write: the write finds the key gone and keeps no renewed token (K10 Section 15.7).
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn w7_a_renewal_signed_by_a_key_removed_meanwhile_keeps_nothing(pool: PgPool) {
    let now = database_now(&pool).await;
    let daemon = keyed(&pool, pve(), now, 11).await;
    let signer = daemon.key_id();
    let mut tx = pool.begin().await.unwrap();
    device_key::store::retire_all(&mut tx, pve(), now)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let next = DaemonToken::from_random([12; 32]);
    let renewal = renew(&pool, (&daemon.token, next), (None, Some(&signer)), now)
        .await
        .unwrap();
    assert!(matches!(renewal, Renewal::SignerGone));
    assert_eq!(token_hashes(&pool).await.1, None);
}
