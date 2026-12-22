//! The time of `containers` through the router, the hub's SSH link and a device on loopback that
//! prints 60 lines of `docker ps` at once (HOST-001), and of a bare SSH client on the same device.
//! The release hub refuses loopback, so this runs in the test build, in release form:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --test it containers::bench -- --ignored --nocapture`

mod device;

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

use self::device::{CONTAINERS, Device, PASSWORD, USER};
use super::DOCKER_HOST;
use crate::hub::{Hub, dependencies, set_operator};

const WARM_UPS: usize = 5;
const REQUESTS: usize = 40;

/// The document of the Hosting page, as the hub bench froze it from the client.
fn document() -> String {
    let frozen = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../quality/src/bench/hub/documents/documents.json"
    );
    let frozen: Value = serde_json::from_str(&std::fs::read_to_string(frozen).unwrap()).unwrap();
    frozen["documents"]["Containers"]
        .as_str()
        .unwrap()
        .to_owned()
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

fn report(name: &str, mut samples: Vec<Duration>) {
    samples.sort_unstable();
    let median = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    println!("METRIC {name}.p50 {median:.3} ms");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn host_001_bench_the_containers_of_a_device(pool: PgPool) {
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

    let document = document();
    let (mut through_the_hub, mut alone) = (Vec::new(), Vec::new());
    for round in 0..WARM_UPS + REQUESTS {
        let started = Instant::now();
        let text = hub
            .post_text(Some(&token), &document, json!({ "deviceId": DOCKER_HOST }))
            .await;
        let hub_time = started.elapsed();
        let answer: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            answer["data"]["containers"].as_array().map(Vec::len),
            Some(CONTAINERS),
            "{answer}"
        );
        let started = Instant::now();
        let bytes = device.read_alone().await;
        let device_time = started.elapsed();
        assert_eq!(bytes, device.listing_bytes);
        if round >= WARM_UPS {
            through_the_hub.push(hub_time);
            alone.push(device_time);
        }
    }
    assert_eq!(device.commands(), 2 * (WARM_UPS + REQUESTS));
    report("Containers", through_the_hub);
    report("device_alone", alone);
}
