//! One device reports one account for each profile of a program (K8 Sections 4 and 8.2, K2
//! migrations 1023 and 1024; R-784, OD-E37), with the handle of its profile.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::Pusher;
use super::accounts::{ACCOUNTS, SHARED, account, push};
use crate::daemon::harness::{Daemons, PVE_01, pushing_now};

const SECOND: &str = "bb9a0c55e1d24b7aa0b1c2d3e4f5061728394a5b6c7d8e9f00112233445566ff";

fn accounts_of(answer: &Value) -> Vec<Value> {
    answer["data"]["agentUsage"]["accounts"]
        .as_array()
        .unwrap()
        .clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_accountprofiles_one_device_keeps_two_accounts_of_one_program(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;

    let (status, body) = push(
        &pusher,
        0,
        json!([account(SHARED, 20), account(SECOND, 70)]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["accountProfiles"], true,
        "the hub says that it takes one account for each profile"
    );
    let listed = accounts_of(&daemons.operate(ACCOUNTS, json!({})).await);
    assert_eq!(listed.len(), 2, "{listed:?}");
    for one in &listed {
        assert_eq!(one["devices"].as_array().unwrap().len(), 1);
        let used = if one["key"] == SHARED { 20 } else { 70 };
        assert_eq!(
            one["limits"][0]["usedPercent"], used,
            "each account keeps its own limits"
        );
    }

    assert_eq!(
        push(&pusher, 1, json!([account(SECOND, 75)])).await.0,
        StatusCode::OK
    );
    let listed = accounts_of(&daemons.operate(ACCOUNTS, json!({})).await);
    assert_eq!(
        listed.len(),
        1,
        "a key that the list no longer names is deleted"
    );
    assert_eq!(listed[0]["key"], SECOND);
    assert_eq!(listed[0]["limits"][0]["usedPercent"], 75);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_accountprofiles_the_same_source_and_key_twice_is_refused(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;
    let twice = json!([account(SHARED, 20), account(SHARED, 30)]);
    assert_eq!(push(&pusher, 0, twice).await.0, StatusCode::BAD_REQUEST);
    let nine: Vec<Value> = (0..9)
        .map(|n| account(&format!("{n:x}{}", &SHARED[1..]), 10))
        .collect();
    assert_eq!(
        push(&pusher, 1, Value::Array(nine)).await.0,
        StatusCode::BAD_REQUEST,
        "at most 8 accounts"
    );
}

fn in_profile(key: &str, profile: &str) -> Value {
    let mut one = account(key, 20);
    one["profile"] = json!(profile);
    one
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_profilehandle_the_hub_keeps_the_handle_of_each_account(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;

    let (status, body) = push(
        &pusher,
        0,
        json!([account(SHARED, 20), in_profile(SECOND, "work-2")]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["profileHandles"], true,
        "the hub says that it keeps the handle"
    );
    let listed = accounts_of(&daemons.operate(ACCOUNTS, json!({})).await);
    let profile_of = |key: &str| {
        listed
            .iter()
            .find(|one| one["key"] == key)
            .map(|one| one["profile"].clone())
    };
    assert_eq!(profile_of(SECOND), Some(json!("work-2")));
    assert_eq!(
        profile_of(SHARED),
        Some(Value::Null),
        "the usual folder has none"
    );

    push(&pusher, 1, json!([account(SECOND, 20)])).await;
    let listed = accounts_of(&daemons.operate(ACCOUNTS, json!({})).await);
    assert_eq!(
        listed[0]["profile"],
        Value::Null,
        "a report with no profile clears it"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_profilehandle_a_handle_of_another_form_is_refused_before_it_is_written(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pusher = Pusher::new(&daemons, PVE_01, now).await;
    for bad in ["usual", "Work", "-x", &"a".repeat(33)] {
        let (status, _) = push(&pusher, 0, json!([in_profile(SHARED, bad)])).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
    }
    let listed = accounts_of(&daemons.operate(ACCOUNTS, json!({})).await);
    assert!(listed.is_empty(), "{listed:?}");
}
