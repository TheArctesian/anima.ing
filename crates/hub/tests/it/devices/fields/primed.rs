//! API-005: `Query.devices` reads the fields of its page ahead, one read for the whole page, so
//! the Devices page costs the same statements however many devices it shows; each device shows
//! what it shows when it is read alone (CHK-004, CHK-006, CHK-011).

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::events::Bus,
    schema::{HubSchema, build_schema},
};
use serde_json::Value;
use sqlx::PgPool;

use super::{PVE_01, seed_standing};
use crate::{
    devices::{
        batching::counting_pool,
        graphql_read::add_bulk,
        harness::{data, now},
    },
    hub::dependencies,
};

/// The fields of a device on the client's Devices page (`apps/client/src/lib/devices/api.ts`).
const NODE: &str = "id name host ip kind tags maintenance status uptime(window: DAY) os \
    distribution macAddress metricsSource site { id name } readings { at cpuPercent } \
    batteries { name state } accessWarnings webInterfaces { id label url } rdp { enabled } \
    vnc { enabled username } ssh { enabled hostKey { fingerprintSha256 } } \
    checks { id name status paused heartbeats(first: 50) { edges { node { at status \
    responseTimeMs message } } } }";

/// The statements of one Devices page with the reads ahead: the page, the order's reads, one
/// read for each field above, and the heartbeats of all checks at once (13 or 14 measured; 20
/// when the list resolver reads nothing ahead).
const PAGE_AT_MOST: usize = 14;

const SORTS: [&str; 3] = ["STATUS", "NAME", "UPTIME"];

fn page(sort: &str, filter: &str, first: usize, after: Option<&str>) -> String {
    let after = after.map_or_else(String::new, |cursor| format!(", after: \"{cursor}\""));
    format!(
        "{{ devices(sort: {sort}, first: {first}{after}{filter}) {{ totalCount \
         pageInfo {{ hasNextPage endCursor }} edges {{ node {{ {NODE} }} }} }} }}"
    )
}

fn nodes(result: &Value) -> Vec<Value> {
    let edges = result["devices"]["edges"].as_array().unwrap();
    edges.iter().map(|edge| edge["node"].clone()).collect()
}

fn hub_schema(pool: &PgPool) -> HubSchema {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now()));
    build_schema(dependencies(pool, clock, Bus::new(1)))
}

async fn statements_of(
    schema: &HubSchema,
    statements: &AtomicUsize,
    query: &str,
) -> (usize, usize) {
    statements.store(0, Ordering::SeqCst);
    let shown = nodes(&data(schema, query).await).len();
    (statements.load(Ordering::SeqCst), shown)
}

/// Three beats of each check of PVE-01, a second apart, the last one down with a message. The
/// fixed clock is outside the window of `checks.ensure_day_partition`, so its day is made here.
async fn record_beats(pool: &PgPool) {
    let day = now().date_naive();
    sqlx::query(&format!(
        "CREATE TABLE IF NOT EXISTS checks.heartbeats_{} PARTITION OF checks.heartbeats \
         FOR VALUES FROM ('{day}T00:00:00Z') TO ('{}T00:00:00Z')",
        day.format("%Y%m%d"),
        day.succ_opt().unwrap()
    ))
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO checks.heartbeats (check_id, at, status, response_time_ms, message) \
         SELECT c.id, $2 - make_interval(secs => n), CASE n WHEN 1 THEN 'down' ELSE 'up' END, \
                12, CASE n WHEN 1 THEN 'refused' END \
         FROM checks.checks c, generate_series(1, 3) n WHERE c.device_id = $1::text::uuid",
    )
    .bind(PVE_01)
    .bind(now())
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices", "checks"))
)]
async fn api_005_the_devices_page_costs_the_same_statements_for_13_or_36_devices(pool: PgPool) {
    let (counted, statements) = counting_pool(&pool).await;
    let schema = hub_schema(&counted);
    seed_standing(&pool).await;
    let mut few = Vec::new();
    for sort in SORTS {
        few.push(statements_of(&schema, &statements, &page(sort, "", 200, None)).await);
    }
    add_bulk(&pool, 2, 23).await;
    for (sort, (few, shown)) in SORTS.into_iter().zip(few) {
        let (many, more) = statements_of(&schema, &statements, &page(sort, "", 200, None)).await;
        assert_eq!((shown, more), (13, 36));
        assert!(
            few == many && many <= PAGE_AT_MOST,
            "Query.devices sorted by {sort}: {few} statements for 13 devices, {many} for 36, \
             at most {PAGE_AT_MOST}; read the page ahead in the list resolver with \
             schema::primed (API-005)"
        );
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices", "checks"))
)]
async fn api_005_each_device_of_a_page_shows_what_it_shows_alone_in_each_order_and_filter(
    pool: PgPool,
) {
    let schema = hub_schema(&pool);
    seed_standing(&pool).await;
    record_beats(&pool).await;
    let filters = [
        "",
        ", filter: { status: [DOWN, MAINTENANCE] }",
        ", filter: { name: \"o\" }",
    ];
    for sort in SORTS {
        for filter in filters {
            let first = data(&schema, &page(sort, filter, 4, None)).await;
            let cursor = first["devices"]["pageInfo"]["endCursor"].as_str().unwrap();
            let rest = data(&schema, &page(sort, filter, 200, Some(cursor))).await;
            for node in nodes(&first).into_iter().chain(nodes(&rest)) {
                let alone = format!(
                    "{{ device(id: \"{}\") {{ {NODE} }} }}",
                    node["id"].as_str().unwrap()
                );
                let alone = data(&schema, &alone).await;
                assert_eq!(node, alone["device"], "sorted by {sort}{filter}");
            }
        }
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices", "checks"))
)]
async fn chk_006_a_device_changed_after_a_page_shows_its_new_status_in_the_mutation(pool: PgPool) {
    let schema = hub_schema(&pool);
    seed_standing(&pool).await;
    let before = data(&schema, &page("STATUS", "", 1, None)).await;
    assert_eq!(nodes(&before)[0]["status"], "DOWN");
    let changed = data(
        &schema,
        &format!(
            "mutation {{ updateDevice(id: \"{PVE_01}\", input: {{ maintenance: true }}) \
             {{ status checks {{ status }} }} }}"
        ),
    )
    .await;
    assert_eq!(changed["updateDevice"]["status"], "MAINTENANCE");
    assert_eq!(
        changed["updateDevice"]["checks"][0]["status"],
        "MAINTENANCE"
    );
}
