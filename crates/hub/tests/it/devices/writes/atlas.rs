//! D18-ATLAS-RESOLVE through the signed-in GraphQL surface over PostgreSQL.
use super::super::{
    DOCKER_HOST, PVE_01,
    harness::{
        data, error_json, now, schema_for, schema_with_clock, validation_fields, with_variables,
    },
};
use anima_hub::clock::FixedClock;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

mod inventory;

const MAP: &str = "{deviceMap{deviceId locationStatus shareLocation confidence inherited
    expiresAt source latitude longitude accuracy automaticLocation pinName pinLatitude pinLongitude category}}";
const PLACE: &str =
    "mutation($id:ID!,$p:DevicePlacementInput){setDevicePlacement(deviceId:$id,input:$p)}";
const CLEAR: &str = "mutation($ids:[ID!]!){clearDevicePins(deviceIds:$ids)}";
const NODE: &str = "0190a000-0000-7000-8002-000000000003";
const PEER: &str = "0190a000-0000-7000-8002-000000000004";

async fn snapshot(pool: &PgPool, elapsed: TimeDelta) -> Value {
    let (schema, _) = schema_with_clock(pool, Arc::new(FixedClock(now() + elapsed)));
    data(&schema, MAP).await["deviceMap"].take()
}

fn entry<'a>(rows: &'a Value, id: &str) -> &'a Value {
    rows.as_array()
        .unwrap()
        .iter()
        .find(|row| row["deviceId"] == id)
        .unwrap()
}

async fn place(pool: &PgPool, id: &str, input: Value) {
    let result = with_variables(&schema_for(pool), PLACE, json!({"id":id,"p":input})).await;
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.data.into_json().unwrap()["setDevicePlacement"], true);
}

async fn seed(pool: &PgPool) {
    sqlx::raw_sql(include_str!("atlas.sql"))
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn corroboration_ends_on_movement_or_network_expiry(pool: PgPool) {
    seed(&pool).await;
    let rows = snapshot(&pool, TimeDelta::seconds(119)).await;
    let phone = entry(&rows, PVE_01);
    assert_eq!(phone["source"], "gps");
    assert_eq!(phone["confidence"], "high");
    assert_eq!(phone["shareLocation"], true);
    for id in [NODE, PEER] {
        let node = entry(&rows, id);
        assert_eq!(node["inherited"], true);
        assert_eq!(node["source"], "inherited");
        assert_eq!(node["confidence"], "medium");
        assert_eq!(node["latitude"], 53.35);
        assert!(node["accuracy"].as_f64().unwrap() > 12.);
        assert_eq!(expiry(node), now() + TimeDelta::minutes(2));
    }
    sqlx::query(
        "UPDATE devices.map_network SET token=sha256('lan-b') WHERE device_id=$1::text::uuid",
    )
    .bind(NODE)
    .execute(&pool)
    .await
    .unwrap();
    let moved = snapshot(&pool, TimeDelta::seconds(119)).await;
    assert!(entry(&moved, NODE)["latitude"].is_null());
    assert_eq!(entry(&moved, PEER)["inherited"], true);
    let expired = snapshot(&pool, TimeDelta::minutes(2)).await;
    assert!(entry(&expired, PEER)["latitude"].is_null());
    assert_eq!(entry(&expired, PVE_01)["locationStatus"], "current");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn conflicting_or_unsigned_observers_cannot_corroborate(pool: PgPool) {
    seed(&pool).await;
    for (change, corroborated) in [
        (
            "UPDATE devices.map_fixes SET latitude=40 WHERE device_id=$1::text::uuid",
            false,
        ),
        (
            "UPDATE devices.map_fixes SET latitude=53.35 WHERE device_id=$1::text::uuid",
            true,
        ),
        (
            "UPDATE devices.map_reporting SET signed_fix_at=NULL WHERE device_id=$1::text::uuid",
            false,
        ),
    ] {
        sqlx::query(change)
            .bind(DOCKER_HOST)
            .execute(&pool)
            .await
            .unwrap();
        let rows = snapshot(&pool, TimeDelta::zero()).await;
        assert_eq!(entry(&rows, NODE)["inherited"], corroborated);
        assert_eq!(entry(&rows, NODE)["latitude"].is_null(), !corroborated);
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn consent_changes_survive_reopening_the_schema(pool: PgPool) {
    seed(&pool).await;
    place(&pool, PVE_01, json!({"shareLocation":false})).await;
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    assert_eq!(entry(&rows, PVE_01)["latitude"], 53.35);
    assert!(entry(&rows, NODE)["latitude"].is_null());
    place(&pool, PVE_01, json!({"shareLocation":true})).await;
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    assert!(entry(&rows, NODE)["latitude"].is_null());
    place(&pool, PVE_01, json!({"automaticLocation":false})).await;
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    let phone = entry(&rows, PVE_01);
    assert_eq!(phone["locationStatus"], "disabled");
    assert_eq!(phone["automaticLocation"], false);
    assert_eq!(phone["shareLocation"], false);
    assert!(phone["latitude"].is_null());
    place(&pool, PVE_01, json!({"automaticLocation":true})).await;
    let rows = snapshot(&pool, TimeDelta::seconds(1)).await;
    assert!(entry(&rows, PVE_01)["latitude"].is_null());
    assert_eq!(entry(&rows, PVE_01)["shareLocation"], false);
}

fn expiry(row: &Value) -> DateTime<Utc> {
    row["expiresAt"].as_str().unwrap().parse().unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn offline_positions_age_without_a_cleanup_job(pool: PgPool) {
    seed(&pool).await;
    let fresh = snapshot(&pool, TimeDelta::seconds(299)).await;
    let phone = entry(&fresh, PVE_01);
    assert_eq!(phone["locationStatus"], "current");
    assert_eq!(expiry(phone), now() + TimeDelta::minutes(5));
    for age in [
        TimeDelta::minutes(5),
        TimeDelta::days(7) - TimeDelta::seconds(1),
    ] {
        let retained = snapshot(&pool, age).await;
        let phone = entry(&retained, PVE_01);
        assert_eq!(phone["locationStatus"], "last-known");
        assert_eq!(phone["confidence"], "low");
        assert_eq!(phone["latitude"], 53.35);
        assert_eq!(expiry(phone), now() + TimeDelta::days(7));
    }
    let expired = snapshot(&pool, TimeDelta::days(7)).await;
    let phone = entry(&expired, PVE_01);
    assert_eq!(phone["locationStatus"], "unavailable");
    for key in ["source", "latitude", "longitude", "accuracy", "expiresAt"] {
        assert!(phone[key].is_null(), "{key}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn clear_is_atomic_and_preserves_categories(pool: PgPool) {
    seed(&pool).await;
    let ids = [PVE_01, DOCKER_HOST];
    for id in ids {
        place(
            &pool,
            id,
            json!({"pinName":"Lab","pinLatitude":35.5,"pinLongitude":55.0,"category":"server"}),
        )
        .await;
    }
    sqlx::query("UPDATE devices.map_fixes SET observed_at=observed_at-interval '5 minutes' WHERE device_id=$1::text::uuid")
        .bind(DOCKER_HOST).execute(&pool).await.unwrap();
    let schema = schema_for(&pool);
    let refused = with_variables(&schema, CLEAR, json!({"ids":ids})).await;
    assert_eq!(validation_fields(&error_json(&refused)), ["deviceIds"]);
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    for id in ids {
        let row = entry(&rows, id);
        assert_eq!(row["pinName"], "Lab");
        assert_eq!(row["pinLatitude"], 35.5);
        assert_eq!(row["latitude"], 53.35);
    }
    sqlx::query(
        "UPDATE devices.map_fixes SET observed_at=$1,latitude=40 WHERE device_id=$2::text::uuid",
    )
    .bind(now())
    .bind(DOCKER_HOST)
    .execute(&pool)
    .await
    .unwrap();
    let accepted = with_variables(&schema, CLEAR, json!({"ids":ids})).await;
    assert!(accepted.errors.is_empty(), "{:?}", accepted.errors);
    assert_eq!(accepted.data.into_json().unwrap()["clearDevicePins"], true);
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    for id in ids {
        let row = entry(&rows, id);
        for key in ["pinName", "pinLatitude", "pinLongitude"] {
            assert!(row[key].is_null(), "{key}");
        }
        assert_eq!(row["category"], "server");
    }
    assert_eq!(entry(&rows, DOCKER_HOST)["latitude"], 40.0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn signed_out_requests_cannot_read_or_clear(pool: PgPool) {
    seed(&pool).await;
    place(
        &pool,
        PVE_01,
        json!({"pinName":"Lab","pinLatitude":35.5,"pinLongitude":55.0}),
    )
    .await;
    let schema = schema_for(&pool);
    for query in [
        MAP.to_owned(),
        format!(r#"mutation{{clearDevicePins(deviceIds:["{PVE_01}"])}}"#),
    ] {
        let result = schema.execute(async_graphql::Request::new(query)).await;
        assert_eq!(error_json(&result)["extensions"]["code"], "UNAUTHENTICATED");
        assert!(result.data.into_json().unwrap().is_null());
    }
    let rows = snapshot(&pool, TimeDelta::zero()).await;
    assert_eq!(entry(&rows, PVE_01)["pinName"], "Lab");
}
