//! The time of `containers` and of `containerStorage` through the router, the hub's SSH link and a
//! device on loopback that prints its answer at once: 60 containers (HOST-001), or 200 images and 200
//! volumes (HOST-020). Beside each, the time of a bare SSH client on the same device.
//! The release hub refuses loopback, so this runs in the test build, in release form:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --test it containers::bench -- --ignored --nocapture`

mod device;
mod listings;

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anima_hub::{
    clock::{Clock, SystemClock},
    fleet::{events::Bus, targets::AddressPolicy},
};
use russh::keys::HashAlg;
use serde_json::{Value, json};
use sqlx::PgPool;

use self::{
    device::{Device, PASSWORD, USER},
    listings::{CONTAINERS, IMAGES, VOLUMES},
};
use super::DOCKER_HOST;
use crate::hub::{Hub, dependencies, set_operator};

const WARM_UPS: usize = 5;
const REQUESTS: usize = 40;

/// A document of the client, as the hub bench froze it.
pub fn document(name: &str) -> String {
    let frozen = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../quality/src/bench/hub/documents/documents.json"
    );
    let frozen: Value = serde_json::from_str(&std::fs::read_to_string(frozen).unwrap()).unwrap();
    frozen["documents"][name].as_str().unwrap().to_owned()
}

/// Points `docker-host` at the device, with its host key accepted.
async fn point_at(pool: &PgPool, device: &Device) {
    sqlx::query("update devices.devices set host = '127.0.0.1' where id = $1::text::uuid")
        .bind(DOCKER_HOST)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("update devices.ssh_settings set port = $2, username = $3, auth = 'password' where device_id = $1::text::uuid")
        .bind(DOCKER_HOST)
        .bind(i32::from(device.port))
        .bind(USER)
        .execute(pool)
        .await
        .unwrap();
    let blob = device.host_key.to_openssh().unwrap();
    sqlx::query(
        "insert into trust.host_keys (device_id, algorithm, fingerprint_sha256, public_key, \
             first_seen_at, accepted_at, accepted_by) \
         select $1::text::uuid, 'ssh-ed25519', $2, $3, now(), now(), id from access.operators",
    )
    .bind(DOCKER_HOST)
    .bind(device.host_key.fingerprint(HashAlg::Sha256).to_string())
    .bind(blob.split(' ').nth(1).unwrap())
    .execute(pool)
    .await
    .unwrap();
}

/// Prints the median for `bench.py`.
pub fn report(name: &str, mut samples: Vec<Duration>) {
    samples.sort_unstable();
    let median = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    println!("METRIC {name}.p50 {median:.3} ms");
}

/// One page that reads the device: its document, the command that the device then runs, what the
/// device prints, and whether an answer holds all of it.
struct Page {
    name: &'static str,
    command: &'static str,
    printed: usize,
    whole: fn(&Value) -> bool,
}

async fn time(hub: &Hub, token: &str, device: &Device, page: &Page) {
    let document = document(page.name);
    let before = device.commands();
    let (mut through_the_hub, mut alone) = (Vec::new(), Vec::new());
    for round in 0..WARM_UPS + REQUESTS {
        let started = Instant::now();
        let text = hub
            .post_text(Some(token), &document, json!({ "deviceId": DOCKER_HOST }))
            .await;
        let hub_time = started.elapsed();
        let answer: Value = serde_json::from_str(&text).unwrap();
        assert!((page.whole)(&answer["data"]), "{answer}");
        let started = Instant::now();
        let bytes = device.read_alone(page.command).await;
        let device_time = started.elapsed();
        assert_eq!(bytes, page.printed);
        if round >= WARM_UPS {
            through_the_hub.push(hub_time);
            alone.push(device_time);
        }
    }
    assert_eq!(device.commands() - before, 2 * (WARM_UPS + REQUESTS));
    report(page.name, through_the_hub);
    report(&format!("{}.device_alone", page.name), alone);
}

fn count(list: &Value) -> Option<usize> {
    list.as_array().map(Vec::len)
}

/// Every image and volume, each with the containers that use it.
fn whole_storage(data: &Value) -> bool {
    let storage = &data["containerStorage"];
    let used = |list: &str| {
        let rows = storage[list].as_array().into_iter().flatten();
        rows.filter(|row| count(&row["containers"]) == Some(1))
            .count()
    };
    count(&storage["images"]) == Some(IMAGES)
        && count(&storage["volumes"]) == Some(VOLUMES)
        && (used("images"), used("volumes")) == (CONTAINERS, 2 * CONTAINERS)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn host_001_bench_the_containers_and_the_storage_of_a_device(pool: PgPool) {
    set_operator(&pool).await;
    let device = Device::start();
    point_at(&pool, &device).await;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let mut parts = dependencies(&pool, clock, Bus::new(16));
    parts.policy = AddressPolicy::default().allowing_loopback();
    let hub = Hub::serving(&pool, parts);
    let token = hub.token().await;
    let stored = hub
        .post(
            Some(&token),
            "mutation($id: ID!, $password: String!) { \
                setSshCredential(deviceId: $id, credential: { password: $password }) { credentialStored } }",
            json!({ "id": DOCKER_HOST, "password": PASSWORD }),
        )
        .await;
    assert_eq!(
        stored["data"]["setSshCredential"]["credentialStored"], true,
        "{stored}"
    );

    let containers = Page {
        name: "Containers",
        command: "docker ps",
        printed: listings::containers().len(),
        whole: |data| count(&data["containers"]) == Some(CONTAINERS),
    };
    let storage = Page {
        name: "ContainerStorage",
        command: "docker system df",
        printed: listings::storage().len(),
        whole: whole_storage,
    };
    time(&hub, &token, &device, &containers).await;
    time(&hub, &token, &device, &storage).await;
}
