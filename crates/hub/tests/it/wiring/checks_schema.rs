//! The checks part of the hub schema through `build_schema` (API-005).

use std::sync::atomic::Ordering;

use anima_hub::{fleet::sessions::Live, schema::build_schema};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{data, wired};
use crate::devices::{batching::counting_pool, graphql_read::add_bulk};

const DEVICE_PAGE: &str = "{ devices(first: 200) { edges { node { status uptime(window: DAY) \
    ip checks { status lastHeartbeat { at } uptime(window: DAY) \
    heartbeats(first: 50) { edges { node { status } } } } } } } }";

/// Batched, a page costs about 15 statements, and a debug build can split batches on the large
/// set; per-key loading costs over 1300 statements on 163 devices.
const FEW_AT_MOST: usize = 30;
const MANY_AT_MOST: usize = 200;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices", "checks"))
)]
async fn api_005_the_hub_schema_batches_the_device_and_check_loaders(pool: PgPool) {
    let (counted, statements) = counting_pool(&pool).await;
    let schema = build_schema(wired(&counted, &Live::default()));

    let few = data(&schema, DEVICE_PAGE, json!({})).await;
    let few_statements = statements.swap(0, Ordering::SeqCst);
    add_bulk(&pool, 30, 150).await;
    let many = data(&schema, DEVICE_PAGE, json!({})).await;
    let many_statements = statements.load(Ordering::SeqCst);

    let shown = |page: &Value| page["devices"]["edges"].as_array().unwrap().len();
    assert_eq!((shown(&few), shown(&many)), (13, 163));
    assert!(
        few_statements <= FEW_AT_MOST && many_statements <= MANY_AT_MOST,
        "{few_statements} statements for 13 devices, {many_statements} for 163"
    );
}
