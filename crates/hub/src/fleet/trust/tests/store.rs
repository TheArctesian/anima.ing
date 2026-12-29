//! The store's writes (R-016, K2 "Roles", SEC-007, API-005).

use std::collections::BTreeMap;

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{PgConnection, PgPool};

use super::{ECDSA, ECDSA_FINGERPRINT, ED25519, ED25519_FINGERPRINT};
use crate::{
    fleet::trust::{
        Error, ServerCertificate,
        store::{self, AcceptedCertificate},
    },
    ids::DeviceId,
};

const OPERATOR: &str = "0190a000-0000-7000-8000-000000000001";
const PVE_01: &str = "0190a000-0000-7000-8002-000000000001";
const DOCKER_HOST: &str = "0190a000-0000-7000-8002-000000000002";
const OLLAMA: &str = "0190a000-0000-7000-8002-000000000003";

fn now() -> DateTime<Utc> {
    "2026-11-04T09:00:00Z".parse().unwrap()
}

fn device(id: &str) -> DeviceId {
    id.parse().unwrap()
}

async fn add_operator(pool: &PgPool) {
    sqlx::query(
        "insert into access.operators (id, username, password_hash, created_at) \
         values ($1::text::uuid, 'operator', '$argon2id$x', now())",
    )
    .bind(OPERATOR)
    .execute(pool)
    .await
    .unwrap();
}

const ED25519_KEY: (&str, &str, &str) = ("ssh-ed25519", ED25519, ED25519_FINGERPRINT);
const ECDSA_KEY: (&str, &str, &str) = ("ecdsa-sha2-nistp256", ECDSA, ECDSA_FINGERPRINT);

async fn put_host_key(
    conn: &mut PgConnection,
    device: &str,
    (algorithm, key, fingerprint): (&str, &str, &str),
) {
    sqlx::query(
        "insert into trust.host_keys (device_id, algorithm, fingerprint_sha256, public_key, \
                first_seen_at, accepted_at, accepted_by) \
         values ($1::text::uuid, $2, $3, $4, $5, $5, $6::text::uuid) \
         on conflict (device_id) do update set accepted_at = excluded.accepted_at",
    )
    .bind(device)
    .bind(algorithm)
    .bind(fingerprint)
    .bind(key)
    .bind(now())
    .bind(OPERATOR)
    .execute(conn)
    .await
    .unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn log_006_r_016_runtime_role_reads_and_writes_host_keys(pool: PgPool) {
    add_operator(&pool).await;
    // Detached: a connection whose role changed must not return to the pool (R-019).
    let mut conn = pool.acquire().await.unwrap().detach();
    sqlx::query("set role anima_runtime")
        .execute(&mut conn)
        .await
        .unwrap();

    put_host_key(&mut conn, PVE_01, ED25519_KEY).await;
    put_host_key(&mut conn, PVE_01, ED25519_KEY).await;
    let keys = store::host_keys(&mut conn, &[device(PVE_01)])
        .await
        .unwrap();
    assert_eq!(keys.len(), 1);
}

async fn host_key_scans(conn: &mut PgConnection) -> i64 {
    sqlx::query_scalar(
        "select coalesce(seq_scan, 0) + coalesce(idx_scan, 0) from pg_stat_xact_user_tables \
         where schemaname = 'trust' and relname = 'host_keys'",
    )
    .fetch_one(conn)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn api_005_host_keys_reads_many_devices_in_one_query(pool: PgPool) {
    add_operator(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    put_host_key(&mut conn, PVE_01, ED25519_KEY).await;
    put_host_key(&mut conn, DOCKER_HOST, ECDSA_KEY).await;
    let devices = [device(PVE_01), device(DOCKER_HOST), device(OLLAMA)];

    let mut tx = pool.begin().await.unwrap();
    let keys = store::host_keys(&mut *tx, &devices).await.unwrap();
    let algorithms: BTreeMap<String, &str> = keys
        .iter()
        .map(|(id, key)| (id.to_string(), key.public_key.algorithm()))
        .collect();
    assert_eq!(
        algorithms,
        BTreeMap::from([
            (PVE_01.to_owned(), "ssh-ed25519"),
            (DOCKER_HOST.to_owned(), "ecdsa-sha2-nistp256"),
        ])
    );
    assert_eq!(host_key_scans(&mut tx).await, 1);
    // The measure can tell: one lookup per device scans once per device.
    for one in devices {
        store::host_keys(&mut *tx, &[one]).await.unwrap();
    }
    assert_eq!(host_key_scans(&mut tx).await, 4);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn api_005_host_keys_of_no_devices_runs_no_query(pool: PgPool) {
    let mut tx = pool.begin().await.unwrap();
    // After an error PostgreSQL refuses every statement until the transaction ends.
    sqlx::query("select 1 / 0")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    let keys = store::host_keys(&mut *tx, &[]).await.unwrap();
    assert!(keys.is_empty());
    assert!(store::host_keys(&mut *tx, &[device(PVE_01)]).await.is_err());
}

fn certificate(n: u8, subject: Option<&str>) -> ServerCertificate {
    ServerCertificate {
        fingerprint_sha256: vec![format!("{n:02x}"); 32].join(":"),
        subject: subject.map(str::to_owned),
        not_after: Some(now() + TimeDelta::days(365)),
        first_seen_at: now(),
    }
}

async fn accept(
    conn: &mut PgConnection,
    device_id: &str,
    certificate: &ServerCertificate,
) -> Result<(), Error> {
    let accepted = AcceptedCertificate {
        device: device(device_id),
        protocol: crate::fleet::trust::CertificateProtocol::Rdp,
        certificate,
        by: OPERATOR.parse().unwrap(),
    };
    store::put_server_certificate(conn, &accepted).await
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn sec_007_accepting_a_certificate_replaces_the_device_s_previous_one(pool: PgPool) {
    add_operator(&pool).await;
    // The runtime role, as the hub runs; detached so its role never returns to the pool (R-019).
    let mut conn = pool.acquire().await.unwrap().detach();
    sqlx::query("set role anima_runtime")
        .execute(&mut conn)
        .await
        .unwrap();
    let first = certificate(0xab, Some("CN=desk-01"));
    let second = ServerCertificate {
        first_seen_at: now() + TimeDelta::days(1),
        not_after: None,
        ..certificate(0xcd, None)
    };
    accept(&mut conn, PVE_01, &first).await.unwrap();
    accept(&mut conn, PVE_01, &second).await.unwrap();

    let stored = store::server_certificates(
        &mut conn,
        &[device(PVE_01)],
        crate::fleet::trust::CertificateProtocol::Rdp,
    )
    .await
    .unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[&device(PVE_01)], second);

    let gone = "0190a000-0000-7000-8002-0000000000ff";
    let error = accept(&mut conn, gone, &first).await.unwrap_err();
    assert!(
        matches!(error, Error::NotFound(id) if id == device(gone)),
        "{error:?}"
    );
}

async fn certificate_scans(conn: &mut PgConnection) -> i64 {
    sqlx::query_scalar(
        "select coalesce(seq_scan, 0) + coalesce(idx_scan, 0) from pg_stat_xact_user_tables \
         where schemaname = 'trust' and relname = 'server_certificates'",
    )
    .fetch_one(conn)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn api_005_server_certificates_reads_only_devices_with_one_in_one_query(pool: PgPool) {
    add_operator(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let pve = certificate(0x01, Some("CN=pve-01"));
    let docker = certificate(0x02, None);
    accept(&mut conn, PVE_01, &pve).await.unwrap();
    accept(&mut conn, DOCKER_HOST, &docker).await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    let devices = [device(PVE_01), device(DOCKER_HOST), device(OLLAMA)];
    let stored = store::server_certificates(
        &mut *tx,
        &devices,
        crate::fleet::trust::CertificateProtocol::Rdp,
    )
    .await
    .unwrap();
    assert_eq!(certificate_scans(&mut tx).await, 1);
    assert_eq!(stored.len(), 2, "OLLAMA has no certificate");
    assert_eq!(stored[&device(PVE_01)], pve);
    assert_eq!(stored[&device(DOCKER_HOST)], docker);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn api_005_server_certificates_of_no_devices_runs_no_query(pool: PgPool) {
    let mut tx = pool.begin().await.unwrap();
    // After an error PostgreSQL refuses every statement until the transaction ends.
    sqlx::query("select 1 / 0")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    let stored =
        store::server_certificates(&mut *tx, &[], crate::fleet::trust::CertificateProtocol::Rdp)
            .await
            .unwrap();
    assert!(stored.is_empty());
    assert!(
        store::server_certificates(
            &mut *tx,
            &[device(PVE_01)],
            crate::fleet::trust::CertificateProtocol::Rdp
        )
        .await
        .is_err()
    );
}
