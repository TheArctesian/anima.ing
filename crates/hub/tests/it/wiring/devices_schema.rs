//! WP-06 H-2: the devices part of the hub schema answers through `build_schema` (API-005).

use std::sync::atomic::Ordering;

use anima_hub::{fleet::sessions::Live, schema::build_schema};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{FINGERPRINT, PVE_01, accept_key, add_operator, data, wired};
use crate::devices::{batching::counting_pool, credential::store_password, graphql_read::add_bulk};

const NESTED: &str = "{ \
    devices(first: 200) { edges { node { id name site { name } \
        ssh { credentialStored hostKey { fingerprintSha256 } } } } } \
    sites { devices(first: 200) { edges { node { site { name } } } } } }";

/// Batched, 13 devices cost 8 statements; loading per key costs over 40.
const FEW_AT_MOST: usize = 12;

/// Loaders wait 1 ms for keys, so a debug-build batch of 163 devices can split; per key costs over 480.
const MANY_AT_MOST: usize = 80;

fn host_keys(result: &Value) -> (Vec<&str>, usize) {
    let edges = result["devices"]["edges"].as_array().unwrap();
    let keys = edges
        .iter()
        .filter_map(|edge| edge["node"]["ssh"]["hostKey"]["fingerprintSha256"].as_str())
        .collect();
    (keys, edges.len())
}

/// The devices shown with a stored SSH credential.
fn with_credential(result: &Value) -> Vec<&str> {
    let edges = result["devices"]["edges"].as_array().unwrap();
    edges
        .iter()
        .filter(|edge| edge["node"]["ssh"]["credentialStored"] == true)
        .map(|edge| edge["node"]["id"].as_str().unwrap())
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn api_005_the_hub_schema_batches_sites_devices_credentials_and_host_keys(pool: PgPool) {
    add_operator(&pool).await;
    accept_key(&pool, PVE_01, "operator").await;
    store_password(&pool, PVE_01, "a-throwaway-password").await;
    let (counted, statements) = counting_pool(&pool).await;
    let schema = build_schema(wired(&counted, &Live::default()));

    let few = data(&schema, NESTED, json!({})).await;
    let few_statements = statements.swap(0, Ordering::SeqCst);
    add_bulk(&pool, 30, 150).await;
    let many = data(&schema, NESTED, json!({})).await;
    let many_statements = statements.load(Ordering::SeqCst);

    assert_eq!(host_keys(&few), (vec![FINGERPRINT], 13));
    assert_eq!(host_keys(&many), (vec![FINGERPRINT], 163));
    assert_eq!(with_credential(&few), [PVE_01]);
    assert_eq!(with_credential(&many), [PVE_01]);
    assert!(
        few_statements <= FEW_AT_MOST && many_statements <= MANY_AT_MOST,
        "{few_statements} statements for 13 devices, {many_statements} for 163"
    );
}
