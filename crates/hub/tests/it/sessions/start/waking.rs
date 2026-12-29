//! `startSession` on a Down device tries the wake relay first (K4 §1, RA-031), and its ticket
//! says why no packet left (TRL-004).

use anima_hub::fleet::sessions::Live;
use serde_json::Value;
use sqlx::PgPool;

use crate::sessions::{
    DOCKER_HOST, PVE_01, add_operator,
    harness::schema_at,
    now,
    starting::{display, protocol_start_request},
};

const NO_RELAY_KEY: &str = "No Wake-on-LAN packet was sent: no host key is accepted for the \
                            wake relay. Test its connection and accept its key.";

async fn waking_pve_01(pool: &PgPool, status: &str) {
    add_operator(pool).await;
    for statement in [
        "update devices.vnc_settings set enabled = true where device_id = $1::text::uuid",
        "update devices.devices set mac_address = 'aa:bb:cc:dd:ee:ff' where id = $1::text::uuid",
    ] {
        sqlx::query(statement)
            .bind(PVE_01)
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "update devices.sites set wake_relay_device_id = $2::text::uuid \
         where id = (select site_id from devices.devices where id = $1::text::uuid)",
    )
    .bind(PVE_01)
    .bind(DOCKER_HOST)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into checks.checks (id, device_id, type, name, config, status) \
         values (gen_random_uuid(), $1::text::uuid, 'icmp', 'Ping', \
                 '{\"timeoutMs\":2000,\"ipVersion\":\"V4\"}', $2)",
    )
    .bind(PVE_01)
    .bind(status)
    .execute(pool)
    .await
    .unwrap();
}

/// `wakeSent`, `wake` and `wakeNotSent` of the ticket.
async fn wake_sent(pool: &PgPool) -> (Value, Value, Value) {
    let schema = schema_at(pool, now(), &Live::default());
    let response = schema
        .execute(protocol_start_request(PVE_01, "VNC", &display()))
        .await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    let ticket = response.data.into_json().unwrap()["startSession"].clone();
    (
        ticket["wakeSent"].clone(),
        ticket["wake"].clone(),
        ticket["wakeNotSent"].clone(),
    )
}

async fn event_messages(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("select message from events.event_log")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn ra_031_a_down_device_is_tried_and_a_failed_wake_still_starts(pool: PgPool) {
    waking_pve_01(&pool, "down").await;
    let (sent, wake, not_sent) = wake_sent(&pool).await;
    assert_eq!(sent, false);
    assert_eq!(wake, Value::Null);
    assert_eq!(not_sent, NO_RELAY_KEY, "the ticket says why (TRL-004)");
    assert_eq!(event_messages(&pool).await, [NO_RELAY_KEY]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn ra_031_an_up_device_is_not_tried(pool: PgPool) {
    waking_pve_01(&pool, "up").await;
    assert_eq!(
        wake_sent(&pool).await,
        (Value::Bool(false), Value::Null, Value::Null)
    );
    assert_eq!(event_messages(&pool).await, Vec::<String>::new());
}
