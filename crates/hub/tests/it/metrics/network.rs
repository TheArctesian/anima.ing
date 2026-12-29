//! RA-075 through the hub's routes: the interfaces of a push, and the MAC address that the hub
//! fills from them.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::daemon::{
    batches::{batch, point},
    harness::{Daemons, PVE_01, pushing_now},
};

const MAC: &str = "query($id: ID!) { device(id: $id) { macAddress macAddressSource } }";

const WIRED: &str = "3c:22:fb:aa:bb:cc";

fn network_batch(at: DateTime<Utc>, interfaces: Option<Value>) -> Value {
    let series = json!([{ "kind": "cpu_percent" }]);
    let mut pushed = batch(PVE_01, series, vec![point(at, json!([12.5]))]);
    if let Some(interfaces) = interfaces {
        pushed["networkInterfaces"] = interfaces;
    }
    pushed
}

fn desktop(mac: &str) -> Value {
    json!([
        { "kind": "wireless", "ipv4": ["10.0.0.7/16"] },
        { "kind": "wired", "mac": mac, "ipv4": ["192.168.1.20/24"], "defaultRoute": true },
        { "kind": "virtual", "ipv4": ["172.17.0.1/16"] }
    ])
}

async fn stored(pool: &PgPool) -> Vec<(String, Option<String>, Vec<String>, bool)> {
    sqlx::query_as(
        "SELECT kind, mac_address::text, ipv4::text[], default_route \
         FROM devices.network_interfaces WHERE device_id = $1::uuid ORDER BY position",
    )
    .bind(PVE_01)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn events_about_mac(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT message FROM events.event_log WHERE device_id = $1::uuid \
         AND message LIKE 'The MAC address%' ORDER BY at",
    )
    .bind(PVE_01)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ra_075_a_report_is_stored_and_fills_an_empty_mac_address_once(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let at = |step: i64| now - TimeDelta::seconds(40 - 10 * step);

    let pushed = network_batch(at(0), Some(desktop(WIRED)));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let rows = stored(&pool).await;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[1],
        (
            "wired".to_owned(),
            Some(WIRED.to_owned()),
            vec!["192.168.1.20/24".to_owned()],
            true
        )
    );
    let answer = daemons.operate(MAC, json!({ "id": PVE_01 })).await;
    assert_eq!(
        answer["data"]["device"],
        json!({ "macAddress": WIRED, "macAddressSource": "REPORTED" }),
        "{answer}"
    );
    let events = events_about_mac(&pool).await;
    assert_eq!(events.len(), 1);
    assert!(!events[0].contains("3c:22"), "LOG-007: {}", events[0]);

    let unchanged = network_batch(at(1), None);
    assert_eq!(
        daemons.push(&token, &unchanged).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(stored(&pool).await.len(), 3, "absent means unchanged");

    let moved = network_batch(at(2), Some(desktop("3c:22:fb:00:00:01")));
    assert_eq!(daemons.push(&token, &moved).await.0, StatusCode::NO_CONTENT);
    let answer = daemons.operate(MAC, json!({ "id": PVE_01 })).await;
    assert_eq!(
        answer["data"]["device"]["macAddress"], WIRED,
        "a filled address stays"
    );
    assert_eq!(events_about_mac(&pool).await.len(), 1);

    let gone = network_batch(at(3), Some(json!([])));
    assert_eq!(daemons.push(&token, &gone).await.0, StatusCode::NO_CONTENT);
    assert_eq!(stored(&pool).await, []);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ra_075_a_typed_mac_address_is_never_overwritten(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let typed = "aa:bb:cc:dd:ee:ff";
    let update = "mutation($id: ID!, $mac: String!) {
        updateDevice(id: $id, input: { macAddress: $mac }) { macAddress } }";
    let answer = daemons
        .operate(update, json!({ "id": PVE_01, "mac": typed }))
        .await;
    assert_eq!(
        answer["data"]["updateDevice"]["macAddress"], typed,
        "{answer}"
    );

    let pushed = network_batch(now - TimeDelta::seconds(10), Some(desktop(WIRED)));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let answer = daemons.operate(MAC, json!({ "id": PVE_01 })).await;
    assert_eq!(
        answer["data"]["device"],
        json!({ "macAddress": typed, "macAddressSource": "TYPED" })
    );
    assert_eq!(events_about_mac(&pool).await, Vec::<String>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ra_075_the_operator_typing_the_reported_address_again_keeps_it_reported_and_a_new_one_is_typed(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let pushed = network_batch(now - TimeDelta::seconds(10), Some(desktop(WIRED)));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let update = "mutation($id: ID!, $mac: String!) {
        updateDevice(id: $id, input: { macAddress: $mac }) { macAddress macAddressSource } }";
    let same = daemons
        .operate(update, json!({ "id": PVE_01, "mac": WIRED }))
        .await;
    assert_eq!(
        same["data"]["updateDevice"]["macAddressSource"], "REPORTED",
        "{same}"
    );
    let other = daemons
        .operate(update, json!({ "id": PVE_01, "mac": "aa:bb:cc:dd:ee:ff" }))
        .await;
    assert_eq!(other["data"]["updateDevice"]["macAddressSource"], "TYPED");
    let cleared = daemons
        .operate(update, json!({ "id": PVE_01, "mac": "" }))
        .await;
    assert_eq!(
        cleared["data"]["updateDevice"]["macAddressSource"],
        Value::Null
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ra_075_no_address_qualifies_without_a_wired_interface_on_the_default_route(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let laptop = json!([{ "kind": "wireless", "ipv4": ["10.0.0.7/16"], "defaultRoute": true }]);
    let pushed = network_batch(now - TimeDelta::seconds(10), Some(laptop));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let answer = daemons.operate(MAC, json!({ "id": PVE_01 })).await;
    assert_eq!(
        answer["data"]["device"],
        json!({ "macAddress": null, "macAddressSource": null })
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ra_075_a_randomized_address_makes_the_batch_malformed_and_stores_nothing(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let pushed = network_batch(
        now - TimeDelta::seconds(10),
        Some(desktop("3e:22:fb:aa:bb:cc")),
    );
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(stored(&pool).await, []);
}
