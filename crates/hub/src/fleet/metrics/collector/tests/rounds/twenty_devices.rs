//! The time of a round over 20 Linux devices, each an SSH server of its own on loopback with
//! recorded answers. Run it in release form:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --lib rounds::twenty_devices -- --ignored --nocapture`

use std::{
    process::Command,
    time::{Duration, Instant},
};

use sqlx::PgPool;

use super::super::{
    bench::{DOCKER_HOST, PVE_01, WIN_DESKTOP, bench, device, events, set_source, vault},
    server::{PASSWORD, Server, serve},
};
use crate::{
    fleet::credentials::{self, Secret, SshSecret},
    ids::DeviceId,
};

/// With `docker-host`, 20 devices.
const MORE: u32 = 19;
const ROUNDS: u32 = 15;

/// A copy of `docker-host`, its settings and its accepted host key, on a server of its own.
async fn another(pool: &PgPool, number: u32, like: &Server) -> Server {
    let server = serve().await;
    let answers = like.answers.lock().unwrap().clone();
    *server.answers.lock().unwrap() = answers;
    let id = format!("0190a000-0000-7000-8002-0000000001{number:02}");
    for (table, key, changed) in [
        (
            "devices.devices",
            "id",
            serde_json::json!({ "id": id, "name": format!("linux-{number:02}") }),
        ),
        (
            "devices.ssh_settings",
            "device_id",
            serde_json::json!({ "device_id": id, "port": server.port }),
        ),
        (
            "trust.host_keys",
            "device_id",
            serde_json::json!({ "device_id": id }),
        ),
    ] {
        sqlx::query(&format!(
            "insert into {table} select (jsonb_populate_record(t, $2)).* from {table} t \
             where t.{key} = $1::text::uuid"
        ))
        .bind(DOCKER_HOST)
        .bind(changed)
        .execute(pool)
        .await
        .unwrap();
    }
    store_password(pool, device(&id)).await;
    server
}

async fn store_password(pool: &PgPool, id: DeviceId) {
    let mut conn = pool.acquire().await.unwrap();
    let password = SshSecret::Password(Secret::from(PASSWORD.to_owned()));
    credentials::store_ssh(&mut conn, &vault(), (id, "127.0.0.1"), password)
        .await
        .unwrap();
}

/// The counters of `round`, so that each round has rates to store.
fn count_on(server: &Server, round: u32) {
    let busy = 4700 + round * 450;
    let idle = 3700 + round * 150;
    server.answer(
        "cat /proc/stat",
        format!("cpu  {busy} 356 584 {idle} 23 23 0 0 0 0\n").as_bytes(),
    );
    let (received, sent) = (
        987_654_321 + round * 3_000_000,
        123_456_789 + round * 600_000,
    );
    server.answer(
        "cat /proc/net/dev",
        format!(
            "Inter-|   Receive\n face |bytes\n  \
             eth0: {received} 654321    0    0    0     0          0       100 {sent}  234567    0    0    0     0       0          0\n"
        )
        .as_bytes(),
    );
}

/// The processor time of this process in milliseconds, from `ps`, in steps of 10 ms on macOS.
fn processor_ms() -> f64 {
    let pid = std::process::id().to_string();
    let output = Command::new("ps")
        .args(["-o", "cputime=", "-p", &pid])
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    text.trim().split(':').fold(0.0, |total, part| {
        total * 60.0 + part.parse::<f64>().unwrap()
    }) * 1000.0
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn met_001_bench_a_round_over_20_devices(pool: PgPool) {
    let mut bench = bench(&pool, true).await;
    for id in [PVE_01, WIN_DESKTOP] {
        set_source(&pool, id, "none").await;
    }
    let mut servers = Vec::new();
    for number in 1..=MORE {
        servers.push(another(&pool, number, &bench.server).await);
    }
    servers.push(bench.server);

    // The first round also looks for GPUs and stores the drives.
    let started = Instant::now();
    bench.collector.round().await;
    let first = started.elapsed();
    let mut rounds = Vec::new();
    let before = processor_ms();
    for round in 1..=ROUNDS {
        for server in &servers {
            count_on(server, round);
        }
        bench.clock.advance(30);
        let started = Instant::now();
        bench.collector.round().await;
        rounds.push(started.elapsed());
    }
    let processor = processor_ms() - before;

    let opened = usize::try_from(ROUNDS).unwrap() + 1;
    assert!(servers.iter().all(|server| server.connections() == opened));
    assert_eq!(events(&pool).await, [], "no collection failed");
    let samples: i64 = sqlx::query_scalar("select count(*) from metrics.samples")
        .fetch_one(&pool)
        .await
        .unwrap();
    rounds.sort_unstable();
    let ms = |time: Duration| time.as_secs_f64() * 1000.0;
    println!(
        "METRIC CollectorRound.p50 {:.2} ms",
        ms(rounds[rounds.len() / 2])
    );
    println!("METRIC CollectorRound.first {:.2} ms", ms(first));
    println!(
        "METRIC CollectorRound.cpu {:.1} ms",
        processor / f64::from(ROUNDS)
    );
    println!("METRIC CollectorRound.samples {samples} count");
}
