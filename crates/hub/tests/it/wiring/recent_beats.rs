//! `Device.recentBeats`: the bar of a device, newest first over all its checks, through
//! `build_schema`, and in one statement per batch for a page of devices (API-005, DEV-030).

use std::{sync::atomic::Ordering, time::Duration};

use anima_hub::fleet::{
    checks::graphql::recent_beats_loader,
    devices::graphql::{Mutation, Query},
    sessions::Live,
};
use async_graphql::{EmptySubscription, Schema};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PVE_01, clock, data, error_code, hub_schema, signed_in};
use crate::devices::{batching::counting_pool, graphql_read::add_bulk};

const PING: &str = "0190a000-0000-7000-8003-000000000001";
const SSH: &str = "0190a000-0000-7000-8003-000000000002";
/// A check of a different device: its beats are not in the bar of `PVE_01`.
const DOCKER_PING: &str = "0190a000-0000-7000-8003-000000000003";

const BAR: &str = "query($id: ID!, $first: Int) { device(id: $id) { \
    recentBeats(first: $first) { checkId status responseTimeMs message } } }";

/// A beat of `check` that many seconds before the database clock.
async fn beat(pool: &PgPool, check: &str, seconds_ago: i32, status: &str) {
    sqlx::query(
        "SELECT checks.ensure_day_partition(pg_catalog.now() - make_interval(secs => $1::int4))",
    )
    .bind(seconds_ago)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into checks.heartbeats (check_id, at, status, response_time_ms, message) \
         values ($1::text::uuid, pg_catalog.now() - make_interval(secs => $2::int4), $3, $2::int4, $3)",
    )
    .bind(check)
    .bind(seconds_ago)
    .bind(status)
    .execute(pool)
    .await
    .unwrap();
}

fn cells(read: &Value) -> Vec<(&str, i64)> {
    read["device"]["recentBeats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|cell| {
            let check = cell["checkId"].as_str().unwrap();
            (check, cell["responseTimeMs"].as_i64().unwrap())
        })
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices", "checks"))
)]
async fn dev_030_the_bar_holds_the_newest_beats_over_all_the_checks_of_the_device(pool: PgPool) {
    for (check, seconds_ago) in [
        (PING, 50),
        (SSH, 40),
        (PING, 30),
        (SSH, 20),
        (DOCKER_PING, 1),
    ] {
        beat(&pool, check, seconds_ago, "up").await;
    }
    beat(&pool, PING, 10, "down").await;
    let schema = hub_schema(&pool, &Live::default());

    let newest = data(&schema, BAR, json!({ "id": PVE_01, "first": 3 })).await;
    let all = data(&schema, BAR, json!({ "id": PVE_01 })).await;

    assert_eq!(cells(&newest), [(PING, 10), (SSH, 20), (PING, 30)]);
    assert_eq!(
        newest["device"]["recentBeats"][0],
        json!({ "checkId": PING, "status": "DOWN", "responseTimeMs": 10, "message": "down" })
    );
    assert_eq!(
        cells(&all),
        [(PING, 10), (SSH, 20), (PING, 30), (SSH, 40), (PING, 50)]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices", "checks"))
)]
async fn api_006_the_bar_takes_the_page_limits_of_check_heartbeats(pool: PgPool) {
    let schema = hub_schema(&pool, &Live::default());
    for first in [0, -1, 501] {
        let code = error_code(&schema, BAR, json!({ "id": PVE_01, "first": first })).await;
        assert_eq!(code, "VALIDATION", "first: {first}");
    }
    for first in [1, 500] {
        let read = data(&schema, BAR, json!({ "id": PVE_01, "first": first })).await;
        assert_eq!(read["device"]["recentBeats"], json!([]), "first: {first}");
    }
}

const IDS: &str = "{ devices(first: 200) { edges { node { id } } } }";
const BARS: &str = "{ devices(first: 200) { edges { node { id recentBeats { status } } } } }";
/// Long enough that every device of the page asks before the batch runs, also under load (the
/// hub's own 10 ms window split this page into 11 batches at load 27).
const BATCH_WINDOW: Duration = Duration::from_millis(200);

fn bar_lengths(page: &Value) -> Vec<usize> {
    page["devices"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| edge["node"]["recentBeats"].as_array().map_or(0, Vec::len))
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices", "checks"))
)]
async fn api_005_the_bars_of_a_page_of_devices_cost_one_statement(pool: PgPool) {
    add_bulk(&pool, 30, 150).await;
    beat(&pool, PING, 5, "up").await;
    let (counted, statements) = counting_pool(&pool).await;
    let schema = Schema::build(Query, Mutation, EmptySubscription)
        .data(counted.clone())
        .data(clock())
        .data(recent_beats_loader(counted.clone()).delay(BATCH_WINDOW))
        .finish();
    let read = |query: &'static str| {
        let schema = &schema;
        async move {
            let response = schema.execute(signed_in(query, json!({}))).await;
            assert!(response.errors.is_empty(), "{:?}", response.errors);
            response.data.into_json().unwrap()
        }
    };

    let ids = read(IDS).await;
    let without = statements.swap(0, Ordering::SeqCst);
    let bars = read(BARS).await;
    let with = statements.load(Ordering::SeqCst);

    assert_eq!(ids["devices"]["edges"].as_array().unwrap().len(), 163);
    let lengths = bar_lengths(&bars);
    assert_eq!(lengths.len(), 163);
    assert_eq!(lengths.iter().sum::<usize>(), 1, "only the beat of PVE_01");
    assert_eq!(
        with - without,
        1,
        "the bars of 163 devices took {} statements",
        with - without
    );
}
