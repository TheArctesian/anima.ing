use serde_json::Value;
use sqlx::PgPool;

use super::{OLLAMA, PVE_01};
use crate::devices::harness::{data, schema_for};

macro_rules! fixture_test {
    ($(async fn $name:ident($pool:ident: PgPool) $body:block)+) => {$(
        #[sqlx::test(
            migrator = "anima_hub::MIGRATIONS",
            fixtures(path = "../../../fixtures", scripts("devices", "checks"))
        )]
        async fn $name($pool: PgPool) $body
    )+};
}

async fn resolved(pool: &PgPool, device: &str, address: &str) {
    sqlx::query(
        "UPDATE checks.checks SET resolved_ip = $2::inet, last_beat_at = now() \
         WHERE device_id = $1::text::uuid AND name = 'Ping'",
    )
    .bind(device)
    .bind(address)
    .execute(pool)
    .await
    .unwrap();
}

async fn ip_of(pool: &PgPool, device: &str) -> Value {
    let query = format!(r#"{{ device(id: "{device}") {{ ip }} }}"#);
    data(&schema_for(pool), &query).await["device"]["ip"].clone()
}

fixture_test! {
    async fn r_026_ip_is_the_stored_literal_even_when_a_check_resolved_another_address(pool: PgPool) {
        resolved(&pool, PVE_01, "10.10.0.99").await;
        assert_eq!(ip_of(&pool, PVE_01).await, "10.10.0.2");
    }

    async fn r_026_a_device_without_a_literal_shows_the_address_its_check_resolved(pool: PgPool) {
        assert_eq!(ip_of(&pool, OLLAMA).await, Value::Null);
        resolved(&pool, OLLAMA, "10.10.0.77").await;
        assert_eq!(ip_of(&pool, OLLAMA).await, "10.10.0.77");
    }

    async fn r_026_ip_in_a_list_shows_each_devices_own_address(pool: PgPool) {
        resolved(&pool, OLLAMA, "10.10.0.77").await;
        let result = data(&schema_for(&pool), "{ devices(first: 200) { edges { node { name ip } } } }").await;
        let shown: Vec<(&str, Option<&str>)> = result["devices"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["node"]["name"].as_str().unwrap(), e["node"]["ip"].as_str()))
            .collect();
        assert!(shown.contains(&("ollama", Some("10.10.0.77"))), "{shown:?}");
        assert!(shown.contains(&("pve-01", Some("10.10.0.2"))), "{shown:?}");
        assert!(shown.contains(&("pihole", None)), "{shown:?}");
    }
}
