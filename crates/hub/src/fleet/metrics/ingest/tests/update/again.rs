//! U11 final pass H1 (ROL-032): a "Try again" ends when the machine asks for the record of its
//! version after an answer carried `again`. A failure that repeats with the same text thus gets no
//! new try at each push, and a machine that did not act yet still gets `again`.

use std::path::Path;

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::DaemonToken;
use serde_json::{Value, json};
use sqlx::PgPool;
use updater_signature::PublicKey;
use uuid::Uuid;

use super::{
    super::{database_now, enrolled_pve, pve},
    RECORD, batch, post, signed_shelf, wanted,
};
use crate::fleet::rollout::{Cause, Outcome, Try, try_text};

/// A rollout of 0.3.0 whose one step, pve alone, started; the folder held 0.3.0 at its last check.
async fn rollout_started(pool: &PgPool, now: DateTime<Utc>) {
    sqlx::query(
        "INSERT INTO rollout.releases (target, version, replaces_from, restore_needed, size, \
             checked_at) VALUES ('linux-x86_64', '0.3.0', '0.0.0', false, 25, $1)",
    )
    .bind(now)
    .execute(pool)
    .await
    .unwrap();
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO rollout.rollouts (id, version, started_at, actor_kind, first_device_id) \
         VALUES ($1, '0.3.0', $2, 'user', $3)",
    )
    .bind(id)
    .bind(now)
    .bind(pve())
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rollout.steps (rollout_id, position, machines, started_at) \
         VALUES ($1, 0, $2, $3)",
    )
    .bind(id)
    .bind(vec![pve()])
    .bind(now)
    .execute(pool)
    .await
    .unwrap();
}

/// The "Try again" of the newest try of pve, as `tryDeviceUpdateAgain` keeps it.
async fn press(pool: &PgPool, tried: Try, now: DateTime<Utc>) {
    sqlx::query(
        "UPDATE rollout.machines SET again_version = $2, again_asked_at = $3, \
             again_sent_at = NULL, again_from = $4 WHERE device_id = $1",
    )
    .bind(pve())
    .bind(tried.version.to_string())
    .bind(now)
    .bind(try_text(Some(tried)))
    .execute(pool)
    .await
    .unwrap();
}

/// The `update` member of the answer to a push from 0.2.3 whose newest try is `last` (`Null`
/// when the hub tells nothing).
async fn answer(
    pool: &PgPool,
    (now, token): (DateTime<Utc>, &DaemonToken),
    last: &Value,
    shelf: (&Path, PublicKey),
) -> Value {
    let mut pushed = batch(now);
    pushed["daemonVersion"] = json!("0.2.3");
    pushed["update"]["last"] = last.clone();
    let (status, body) = post(pool, (now, token), ("/daemon/v1/push", &pushed), shelf).await;
    assert!(status.is_success(), "{status}");
    body["update"].clone()
}

/// The answers to the pushes that report `last` (the try `tried`): after a "Try again", once more
/// before a record request, and after it; and the status of that request.
async fn around_a_record(pool: &PgPool, last: Value, tried: Try) -> ([Value; 3], StatusCode) {
    let start = database_now(pool).await;
    let token = enrolled_pve(pool, start, 48).await;
    rollout_started(pool, start).await;
    let (root, public) = signed_shelf();
    let shelf = (root.path(), public);
    let at = |step: i64| (start + TimeDelta::seconds(30 * step), &token);
    answer(pool, at(0), &last, shelf).await;
    press(pool, tried, at(0).0).await;
    let first = answer(pool, at(1), &last, shelf).await;
    let repeated = answer(pool, at(2), &last, shelf).await;
    let (record, _) = post(pool, at(3), (RECORD, &wanted()), shelf).await;
    let after = answer(pool, at(4), &last, shelf).await;
    ([first, repeated, after], record)
}

fn told(again: bool) -> Value {
    json!({ "version": "0.3.0", "again": again })
}

fn tried(outcome: Outcome) -> Try {
    Try {
        version: "0.3.0".parse().unwrap(),
        outcome,
        tries: 1,
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_032_a_record_request_after_again_spends_the_try_again_of_a_rollback(pool: PgPool) {
    let last =
        json!({ "version": "0.3.0", "result": "rolled_back", "cause": "no_check", "tries": 1 });
    let rolled_back = tried(Outcome::RolledBack(Cause::NoCheck));
    let ([first, repeated, after], record) = around_a_record(&pool, last, rolled_back).await;
    assert_eq!(first, told(true));
    assert_eq!(
        repeated,
        told(true),
        "the same report: the machine did not act yet"
    );
    assert_eq!(record, StatusCode::OK);
    assert_eq!(after, told(false), "the record request spent the press");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_032_a_record_request_after_again_spends_the_try_again_of_a_refusal(pool: PgPool) {
    let last =
        json!({ "version": "0.3.0", "result": "refused", "cause": "file_mismatch", "tries": 1 });
    let refused = tried(Outcome::Refused(Cause::FileMismatch));
    let ([first, repeated, after], record) = around_a_record(&pool, last, refused).await;
    assert_eq!(first, told(true));
    assert_eq!(
        repeated,
        told(true),
        "a refusal with the same text before the request"
    );
    assert_eq!(record, StatusCode::OK);
    assert_eq!(
        after,
        Value::Null,
        "a refused release waits for a new press"
    );
}
