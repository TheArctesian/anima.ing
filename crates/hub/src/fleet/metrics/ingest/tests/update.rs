//! The update member of a batch and the update routes (K8 Sections 8.1 and 8.3; ROL-009,
//! ROL-023): a batch keeps what the daemon says of its update, and a release goes only to a
//! device to which the hub tells its version. The answers around a "Try again" are in `again`.

mod again;
mod bench;

use std::{path::Path, sync::Arc};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use daemon_core::wire::DaemonToken;
use http_body_util::BodyExt as _;
use release_record::{Database, FORMAT, File, Program, RECORD_FILE, Record, SIGNATURE_FILE};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;
use updater_signature::{PublicKey, SecretKey};

use super::{database_now, enrolled_pve, push, pve};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        events::ClientAddr,
        metrics::ingest::routes::daemon_router_holding,
        rollout::release::{Shelf, public_key},
    },
};

const RECORD: &str = "/daemon/v1/update/record";

/// The program file of the release that these tests sign.
const DAEMON: &[u8] = b"the bytes of anima-daemon";

/// A batch at `now` with an update member; its point is on the 10-second step of a batch (K8).
fn batch(now: DateTime<Utc>) -> Value {
    let at = now.duration_trunc(TimeDelta::seconds(10)).unwrap();
    json!({
        "device": pve().to_string(),
        "series": [{ "kind": "cpu_percent" }],
        "points": [{ "at": at.format("%Y-%m-%dT%H:%M:%SZ").to_string(), "mean": [5.0] }],
        "update": {
            "target": "linux-x86_64",
            "switch": "on",
            "previous": "0.2.3",
            "busy": false,
            "last": { "version": "0.3.0", "result": "rolled_back", "cause": "no_check", "tries": 1 }
        },
    })
}

/// The request of both update routes for 0.3.0 of linux-x86_64.
fn wanted() -> Value {
    json!({ "version": "0.3.0", "target": "linux-x86_64" })
}

/// [`shelf_of`] with the program file of these tests.
fn signed_shelf() -> (tempfile::TempDir, PublicKey) {
    shelf_of(DAEMON)
}

/// A folder of kept releases that holds 0.3.0 of linux-x86_64 with the program file `daemon`,
/// signed with a key of the test (no real key is read), and the public half of that key.
fn shelf_of(daemon: &[u8]) -> (tempfile::TempDir, PublicKey) {
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let text = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    let key = SecretKey::from_key_file(text.as_bytes(), None).unwrap();
    let record = Record {
        format: FORMAT,
        version: "0.3.0".parse().unwrap(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        target: release_record::Target::LinuxX8664,
        replaces_from: "0.0.0".parse().unwrap(),
        database: Database::Compatible,
        files: vec![File::of(Program::Daemon, daemon)],
    };
    let (record, signature) = release_record::sign(&record, &key, 1_800_000_000).unwrap();
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("linux-x86_64/0.3.0");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(RECORD_FILE), record).unwrap();
    std::fs::write(folder.join(SIGNATURE_FILE), signature).unwrap();
    std::fs::write(folder.join(Program::Daemon.name()), daemon).unwrap();
    (root, key.public_key())
}

/// `POST path` with `body` and the bearer `token` at `now`, to a hub whose folder of kept
/// releases is `shelf`, checked with its key: the status and the JSON body (`Null` for none).
async fn post(
    pool: &PgPool,
    (now, token): (DateTime<Utc>, &DaemonToken),
    (path, body): (&str, &Value),
    (shelf, public): (&Path, PublicKey),
) -> (StatusCode, Value) {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let router = daemon_router_holding(pool.clone(), clock, (Shelf::at(shelf), public));
    let mut request = Request::post(path)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token.expose()))
        .body(Body::from(body.to_string()))
        .unwrap();
    let client = ClientAddr("100.64.0.7".parse().unwrap());
    request.extensions_mut().insert(client);
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// The status and the refusal code of `POST path` for 0.3.0 of linux-x86_64, with an empty shelf.
async fn asked(
    pool: &PgPool,
    now: DateTime<Utc>,
    token: &DaemonToken,
    path: &str,
) -> (StatusCode, Value) {
    let shelf_root = tempfile::tempdir().unwrap();
    let shelf = (shelf_root.path(), public_key().unwrap());
    post(pool, (now, token), (path, &wanted()), shelf).await
}

async fn told(pool: &PgPool, version: &str) {
    sqlx::query("UPDATE rollout.machines SET told = $2 WHERE device_id = $1")
        .bind(pve())
        .bind(version)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_023_a_batch_keeps_what_the_daemon_says_of_its_update(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 41).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());

    let kept: (Option<String>, Option<bool>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT target, switch_on, previous, last_result FROM rollout.machines WHERE device_id = $1",
    )
    .bind(pve())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        kept,
        (
            Some("linux-x86_64".to_owned()),
            Some(true),
            Some("0.2.3".to_owned()),
            Some("rolled_back".to_owned()),
        )
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_r_908_a_device_with_no_batch_gets_no_release(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 42).await;
    for path in [RECORD, "/daemon/v1/update/file"] {
        let (status, body) = asked(&pool, now, &token, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(body["error"], "NO_RELEASE", "{path}");
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_a_told_version_that_the_hub_does_not_keep_is_no_release(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 43).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    told(&pool, "0.3.0").await;
    let (status, body) = asked(&pool, now, &token, RECORD).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "NO_RELEASE");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_009_a_request_with_no_token_is_refused(pool: PgPool) {
    let now = database_now(&pool).await;
    let stranger = DaemonToken::from_random([44; 32]);
    let (status, _) = asked(&pool, now, &stranger, RECORD).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// The status of the update check of pve, and how many it has (R-908 item 1).
async fn update_check(pool: &PgPool) -> (i64, Option<String>) {
    sqlx::query_as(
        "SELECT count(*), max(status) FROM checks.checks WHERE device_id = $1 AND type = 'update'",
    )
    .bind(pve())
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_908_a_rollback_of_the_daemon_puts_its_update_check_down(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 45).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    assert_eq!(update_check(&pool).await, (1, Some("down".to_owned())));

    let later = now + TimeDelta::seconds(30);
    assert!(push(&pool, later, &token, &batch(later)).await.is_success());
    assert_eq!(
        update_check(&pool).await.0,
        1,
        "one update check for each device"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn r_908_a_daemon_that_no_longer_updates_itself_loses_its_update_check(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 46).await;
    assert!(push(&pool, now, &token, &batch(now)).await.is_success());
    let later = now + TimeDelta::seconds(30);
    let mut legacy = batch(later);
    legacy.as_object_mut().unwrap().remove("update");
    assert!(push(&pool, later, &token, &legacy).await.is_success());
    assert_eq!(update_check(&pool).await, (0, None));
}

#[cfg(unix)]
fn set_mode(folder: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// U11 final pass H6b: a device with no `update` member gets the highest kept release only when
/// the hub could read which one is the highest (ROL-012, R-908 item 4).
#[cfg(unix)]
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_012_a_device_with_no_update_member_gets_nothing_when_the_folder_cannot_be_listed(
    pool: PgPool,
) {
    let now = database_now(&pool).await;
    let token = enrolled_pve(&pool, now, 47).await;
    let mut legacy = batch(now);
    legacy.as_object_mut().unwrap().remove("update");
    legacy["daemonVersion"] = json!("0.2.3");
    assert!(push(&pool, now, &token, &legacy).await.is_success());
    let (root, public) = signed_shelf();
    let shelf = (root.path(), public);
    let request = (RECORD, &wanted());
    let (status, _) = post(&pool, (now, &token), request, shelf).await;
    assert_eq!(status, StatusCode::OK, "the highest kept release");

    // The folder of the target can be passed but not listed: the release reads, the list fails.
    let target = root.path().join("linux-x86_64");
    set_mode(&target, 0o300);
    let listed = std::fs::read_dir(&target).is_ok();
    let (status, body) = post(&pool, (now, &token), request, shelf).await;
    set_mode(&target, 0o700);
    // A user whom the mode does not bind (root) lists the folder all the same.
    if !listed {
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "NO_RELEASE");
    }
}
