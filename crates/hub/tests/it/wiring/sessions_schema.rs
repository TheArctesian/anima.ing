//! WP-10 handoffs 1 and 2: the sessions part of the hub schema runs on the `Live` that
//! `Dependencies` carries, so a ticket the schema issues is one that `Live` redeems.

use anima_hub::fleet::sessions::Presented;
use anima_hub::fleet::{events::ClientAddr, sessions::Live};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    CLIENT_ADDR, FINGERPRINT, PVE_01, accept_key, add_operator, data, hub_schema, now, session_end,
};

const START: &str = "mutation($input: StartSessionInput!) { startSession(input: $input) { \
                     sessionId token tunnelPath expiresAt } }";

async fn start_on_pve_01(schema: &anima_hub::schema::HubSchema) -> Value {
    let input = json!({ "deviceId": PVE_01, "protocol": "SSH",
                        "display": { "widthPx": 1280, "heightPx": 800 } });
    data(schema, START, json!({ "input": input })).await["startSession"].clone()
}

async fn ready(pool: &PgPool) {
    add_operator(pool).await;
    accept_key(pool, PVE_01, "operator").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_032_start_session_returns_a_ticket_the_hubs_one_live_redeems(pool: PgPool) {
    ready(&pool).await;
    let live = Live::default();
    let schema = hub_schema(&pool, &live);

    let ticket = start_on_pve_01(&schema).await;

    let token = ticket["token"].as_str().unwrap();
    let session = ticket["sessionId"].as_str().unwrap();
    assert!(!token.is_empty(), "{ticket}");
    assert!(
        ticket["tunnelPath"]
            .as_str()
            .unwrap()
            .starts_with("/terminal")
    );
    let client = ClientAddr(CLIENT_ADDR.parse().unwrap());
    let redeemed = live.redeem(Presented::terminal(token, client), now());
    assert!(
        redeemed.is_ok(),
        "the schema's Live is the one Dependencies carries"
    );
    assert_eq!(session_end(&pool, session).await, (false, None));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn sec_006_a_devices_host_key_resolves_through_the_hub_schema(pool: PgPool) {
    ready(&pool).await;
    let schema = hub_schema(&pool, &Live::default());
    let result = data(
        &schema,
        "query($id: ID!) { device(id: $id) { ssh { hostKey { algorithm fingerprintSha256 } } } }",
        json!({ "id": PVE_01 }),
    )
    .await;
    assert_eq!(
        result["device"]["ssh"]["hostKey"],
        json!({ "algorithm": "ssh-ed25519", "fingerprintSha256": FINGERPRINT })
    );
}
