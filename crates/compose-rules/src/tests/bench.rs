//! The time of [`check`] on a file of 32 services, the most that the rules permit (HOST-028):
//! `cargo test --release -p compose-rules bench -- --ignored --nocapture`

use std::{
    fmt::Write as _,
    hint::black_box,
    time::{Duration, Instant},
};

use crate::{Node, Settings, check};

const SERVICES: usize = 32;
const WARM_UPS: usize = 50;
const CALLS: usize = 1000;

fn file() -> String {
    let mut file = "services:\n".to_owned();
    for i in 0..SERVICES {
        write!(
            file,
            r#"  service-{i}:
    image: example/service-{i}:${{TAG_{i}:-1.{i}}}
    command: ["serve", "--port", "8080"]
    environment:
      DATABASE_URL: postgres://app:${{DB_PASSWORD}}@service-0/app
      LOG_LEVEL: info
    restart: unless-stopped
    healthcheck:
      test: ["CMD-SHELL", "curl -f localhost:8080/health"]
      interval: 30s
      retries: 3
    mem_limit: 512m
    ports:
      - target: 8080
        published: {port}
        host_ip: 127.0.0.1
        protocol: tcp
    volumes:
      - type: volume
        source: data-{i}
        target: /data
    networks: [inner]
"#,
            port = 20_000 + i
        )
        .unwrap();
    }
    file.push_str("volumes:\n");
    for i in 0..SERVICES {
        writeln!(file, "  data-{i}:").unwrap();
    }
    file + "networks:\n  inner:\n    internal: true\n"
}

#[test]
#[ignore = "a benchmark; run it alone and in release form"]
fn host_028_bench_the_check_of_a_large_file() {
    let (file, settings) = (file(), Settings::default());
    let environment = "DB_PASSWORD=bench\nTAG_7=2.0\n";
    let mut samples = Vec::with_capacity(CALLS);
    for call in 0..WARM_UPS + CALLS {
        let started = Instant::now();
        let checked = black_box(check(black_box(&file), environment, &settings));
        let took = started.elapsed();
        let document = checked.unwrap().document;
        let services = document.get("services").and_then(Node::entries).unwrap();
        assert_eq!(services.len(), SERVICES);
        if call >= WARM_UPS {
            samples.push(took);
        }
    }
    samples.sort_unstable();
    let median: Duration = samples[CALLS / 2];
    println!(
        "METRIC compose_check.p50 {:.4} ms",
        median.as_secs_f64() * 1000.0
    );
    println!("METRIC compose_check.lines {} count", file.lines().count());
}
