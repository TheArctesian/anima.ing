//! OD-W72: `rolloutPlan` gives the steps that `startRollout` keeps for the same version and first
//! machine (ROL-023, ROL-025), with the hub's own computer alone in the last step (R-908 item 2),
//! the machines that are not connected and those that are left out; it writes nothing, and a read
//! key may read it.

use anima_hub::{
    fleet::rollout::{
        Release, Target,
        store::{self, Arrival, Held},
    },
    ids::DeviceId,
};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::BatchUpdate;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::hub::{Hub, set_operator, start};

const OLD: &str = "0.2.3";
const NEW: &str = "0.3.0";

const PLAN: &str = "query($version: String!, $first: ID) { \
    rolloutPlan(version: $version, firstDeviceId: $first) { version refusal \
        steps { machines { deviceId deviceName connected hubComputer } } \
        leftOut { deviceId deviceName reason } } }";

const START: &str = "mutation($version: String!, $first: ID) { \
    startRollout(version: $version, firstDeviceId: $first) { steps { devices } } }";

/// A device of the devices fixture.
fn device(number: u8) -> DeviceId {
    format!("0190a000-0000-7000-8002-0000000000{number:02}")
        .parse()
        .unwrap()
}

/// `number` pushed at `at` a batch of a daemon that runs `installed` and can update itself.
async fn pushed(pool: &PgPool, number: u8, installed: &str, at: DateTime<Utc>) {
    let member = json!({ "target": "linux-x86_64", "switch": "on", "busy": false });
    let update: BatchUpdate = serde_json::from_value(member).unwrap();
    let arrival = Arrival {
        installed: Some(installed),
        anima_os: false,
        update: Some(&update),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::record(&mut conn, device(number), arrival, at)
        .await
        .unwrap();
}

/// The fleet of these tests: `pve-01` is the hub's own computer, `home-assistant` is not
/// connected, `pihole` is held and `jellyfin` has the new version already.
async fn fleet(pool: &PgPool) {
    let now = start();
    sqlx::query("UPDATE devices.devices SET kind = 'hub' WHERE id = $1")
        .bind(device(1))
        .execute(pool)
        .await
        .unwrap();
    for number in [1, 2, 3, 5] {
        pushed(pool, number, OLD, now).await;
    }
    pushed(pool, 4, OLD, now - TimeDelta::minutes(1)).await;
    pushed(pool, 6, NEW, now).await;
    let mut conn = pool.acquire().await.unwrap();
    store::hold(&mut conn, device(5), true).await.unwrap();
    let release = Release {
        version: NEW.parse().unwrap(),
        target: Target::LinuxX8664,
        replaces_from: "0.1.0".parse().unwrap(),
    };
    let held = Held {
        release,
        restore_needed: false,
        size: 4,
    };
    store::replace(pool, &[held], now).await.unwrap();
}

async fn plan(hub: &Hub, token: &str, version: &str, first: Option<DeviceId>) -> Value {
    let variables = json!({ "version": version, "first": first.map(|id| id.to_string()) });
    let answer = hub.post(Some(token), PLAN, variables).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["rolloutPlan"].clone()
}

/// The device IDs of each step of a plan.
fn planned(plan: &Value) -> Vec<Vec<String>> {
    let steps = plan["steps"].as_array().unwrap();
    steps
        .iter()
        .map(|step| {
            let machines = step["machines"].as_array().unwrap();
            machines
                .iter()
                .map(|one| one["deviceId"].as_str().unwrap().to_owned())
                .collect()
        })
        .collect()
}

/// An API key of the scope READ, as an agent holds one (OD-ROL-9 leaves it the reads).
async fn read_key(hub: &Hub, token: &str) -> String {
    let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({ "name": "plan reader", "scope": "READ", "madeFor": "AGENT",
                        "expiresAt": start() + TimeDelta::days(30) });
    let made = hub
        .post(Some(token), query, json!({ "input": input }))
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{made}"))
        .to_owned()
}

/// What a read must not change.
async fn written(pool: &PgPool) -> (i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM rollout.rollouts), (SELECT count(*) FROM rollout.steps), \
             (SELECT count(*) FROM events.audit_log), \
             (SELECT count(*) FROM rollout.machines WHERE told IS NOT NULL)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn od_w72_the_plan_names_each_step_the_hub_computer_last_and_the_machines_left_out(
    pool: PgPool,
) {
    set_operator(&pool).await;
    fleet(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let read = plan(&hub, &token, NEW, None).await;
    assert_eq!(read["refusal"], Value::Null, "{read}");
    let names: Vec<Vec<&str>> = read["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| {
            let machines = step["machines"].as_array().unwrap();
            machines
                .iter()
                .map(|one| one["deviceName"].as_str().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(
        names,
        [
            vec!["docker-host"],
            vec!["ollama"],
            vec!["home-assistant"],
            vec!["pve-01"]
        ]
    );
    let flags = |name: &str, flag: &str| -> bool {
        let steps = read["steps"].as_array().unwrap();
        let mut machines = steps
            .iter()
            .flat_map(|step| step["machines"].as_array().unwrap());
        let machine = machines.find(|one| one["deviceName"] == name).unwrap();
        machine[flag].as_bool().unwrap()
    };
    assert!(flags("pve-01", "hubComputer") && !flags("docker-host", "hubComputer"));
    assert!(!flags("home-assistant", "connected") && flags("ollama", "connected"));
    assert_eq!(
        read["leftOut"],
        json!([
            { "deviceId": device(5).to_string(), "deviceName": "pihole", "reason": "HELD" },
            { "deviceId": device(6).to_string(), "deviceName": "jellyfin", "reason": "UP_TO_DATE" },
        ])
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn od_w72_the_plan_is_the_steps_that_start_rollout_keeps_and_the_read_writes_nothing(
    pool: PgPool,
) {
    set_operator(&pool).await;
    fleet(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let reader = read_key(&hub, &token).await;
    let before = written(&pool).await;
    let chosen = plan(&hub, &token, NEW, Some(device(3))).await;
    let hub_chooses = plan(&hub, &reader, NEW, None).await;
    assert_eq!(written(&pool).await, before, "a plan writes nothing");
    assert_eq!(planned(&chosen)[0], [device(3).to_string()]);
    assert_ne!(planned(&chosen), planned(&hub_chooses));

    let variables = json!({ "version": NEW, "first": device(3).to_string() });
    let started = hub.post(Some(&token), START, variables).await;
    let steps = started["data"]["startRollout"]["steps"]
        .as_array()
        .unwrap_or_else(|| panic!("{started}"));
    let kept: Vec<Vec<String>> = steps
        .iter()
        .map(|step| serde_json::from_value(step["devices"].clone()).unwrap())
        .collect();
    assert_eq!(kept, planned(&chosen), "the steps that the start kept");

    let after = plan(&hub, &token, NEW, None).await;
    assert_eq!(after["refusal"], "IN_PROGRESS");
    assert_eq!(after["steps"], json!([]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn od_w72_the_plan_says_why_a_start_would_be_refused(pool: PgPool) {
    set_operator(&pool).await;
    fleet(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let refusal = |plan: Value| plan["refusal"].clone();
    assert_eq!(
        refusal(plan(&hub, &token, NEW, Some(device(1))).await),
        "FIRST_MACHINE",
        "the hub's own computer is never first while another machine is included"
    );
    assert_eq!(
        refusal(plan(&hub, &token, NEW, Some(device(5))).await),
        "FIRST_MACHINE",
        "a held machine is left out"
    );
    let unheld = plan(&hub, &token, "0.4.0", None).await;
    assert_eq!(refusal(unheld.clone()), "NO_RELEASE");
    assert_eq!(unheld["steps"], json!([]));
    let invalid = hub
        .post(
            Some(&token),
            PLAN,
            json!({ "version": "0.4", "first": null }),
        )
        .await;
    assert_eq!(invalid["errors"][0]["extensions"]["code"], "VALIDATION");
    let unknown = hub
        .post(
            Some(&token),
            PLAN,
            json!({ "version": NEW, "first": "web-1" }),
        )
        .await;
    assert_eq!(unknown["errors"][0]["extensions"]["code"], "NOT_FOUND");
}
