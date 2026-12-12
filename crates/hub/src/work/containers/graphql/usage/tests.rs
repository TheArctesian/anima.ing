//! A current measurement is visible only on a row of the selected device's authorized inventory.

use std::sync::Arc;

use async_graphql::{EmptyMutation, EmptySubscription, Request, Schema};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        access::Identity,
        events::{Actor, Operator},
        ssh::tests::fixture::now,
    },
    ids::DeviceId,
    work::containers::{
        graphql::Query,
        tests::{ID, LISTED, device, exiting, policy},
    },
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn hosting_use_joins_exact_inventory_through_the_receipt_deadline(pool: PgPool) {
    let exact = "a".repeat(64);
    let other = "b".repeat(64);
    let (selected, schema) = inventory(&pool, &exact, &other).await;
    let read = async || read_usage(&schema, selected).await;
    let absent = json!([
        {"id": exact, "observation": null},
        {"id": other, "observation": null}
    ]);
    let sample = now() - TimeDelta::seconds(120);
    let received = now() - TimeDelta::seconds(90);
    let foreign = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    put(
        &pool,
        foreign,
        (sample, received),
        json!([item(&exact, 13)]),
    )
    .await;
    assert_eq!(read().await, absent);

    let missing_from_docker = "c".repeat(64);
    put(
        &pool,
        selected,
        (sample, received),
        json!([item(&exact, 23), item(&missing_from_docker, 37)]),
    )
    .await;
    let observation = read().await;
    assert_eq!(observation.as_array().unwrap().len(), 2);
    assert_eq!(observation[0]["id"], exact);
    let counters = &observation[0]["observation"];
    assert_eq!(counters["cpuPercent"], Value::Null);
    assert_eq!(counters["memoryBytes"].as_f64(), Some(23.0));
    assert_eq!(counters["memoryLimitBytes"], Value::Null);
    let observed = counters["at"]
        .as_str()
        .unwrap()
        .parse::<DateTime<Utc>>()
        .unwrap();
    assert_eq!(observed, sample);
    assert_eq!(observation[1], absent[1]);

    for off_clock in [
        received - TimeDelta::microseconds(1),
        now() + TimeDelta::microseconds(1),
    ] {
        sqlx::query("UPDATE metrics.container_usage SET received_at = $2 WHERE device_id = $1")
            .bind(selected)
            .bind(off_clock)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(read().await, absent);
    }
}

async fn inventory(
    pool: &PgPool,
    exact: &str,
    other: &str,
) -> (DeviceId, Schema<Query, EmptyMutation, EmptySubscription>) {
    let lines = LISTED.replace(ID, exact).replace(&"a".repeat(72), other);
    let bench = device(pool, exiting(&lines, 0)).await;
    let selected = bench.device.id;
    let schema = Schema::build(Query, EmptyMutation, EmptySubscription)
        .data(pool.clone())
        .data(bench.vault)
        .data(policy())
        .data(Arc::new(FixedClock(now())) as Arc<dyn Clock>)
        .finish();
    (selected, schema)
}

async fn read_usage(
    schema: &Schema<Query, EmptyMutation, EmptySubscription>,
    selected: DeviceId,
) -> Value {
    let query = format!(
        r#"{{ containers(deviceId:"{selected}") {{
            id observation: use {{ cpuPercent memoryBytes memoryLimitBytes at }}
        }} }}"#
    );
    let identity = Identity::api_key_for_tests(
        Operator {
            id: "0190a000-0000-7000-8000-000000000001".parse().unwrap(),
            name: "operator".to_owned(),
            actor: Actor::for_tests(),
        },
        now() + TimeDelta::days(1),
    );
    let response = schema.execute(identity.attach(Request::new(query))).await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    response.data.into_json().unwrap()["containers"].clone()
}

fn item(id: &str, memory: u32) -> Value {
    json!({ "id": id, "cpuPercent": null, "memoryBytes": memory, "memoryLimitBytes": null })
}

async fn put(
    pool: &PgPool,
    device: DeviceId,
    (sample, receipt): (DateTime<Utc>, DateTime<Utc>),
    items: Value,
) {
    sqlx::query(
        "INSERT INTO metrics.container_usage (device_id, sample_at, received_at, items)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(device)
    .bind(sample)
    .bind(receipt)
    .bind(items)
    .execute(pool)
    .await
    .unwrap();
}
