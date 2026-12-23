//! The time until 500 due notifications of one webhook channel are sent to an HTTPS server on
//! loopback. The release hub trusts only the built-in roots, so this runs in the test build, in
//! release form, with a certificate of the test:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --lib dispatch::tests::bench -- --ignored --nocapture`

use std::{
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

use sqlx::{PgPool, postgres::PgPoolOptions};

use super::{NO_CONTENT, answering, channel, dispatcher, queue, start, webhook};
use crate::clock::SystemClock;

const DUE: usize = 500;

async fn unsent(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notifications.outbox WHERE sent_at IS NULL")
        .fetch_one(pool)
        .await
        .unwrap()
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

fn median_ms(mut samples: Vec<Duration>) -> f64 {
    samples.sort_unstable();
    samples[samples.len() / 2].as_secs_f64() * 1000.0
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
#[ignore = "a benchmark; run it alone and in release form"]
async fn d_16_bench_500_due_notifications(pool: PgPool) {
    let hub_pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    let (server, egress) = answering(NO_CONTENT).await;
    let hooks = channel(&pool, "hooks", webhook(&server)).await;
    let now = start(&pool).await;

    // The ticks with no wait between them: the work alone.
    for _ in 0..DUE {
        queue(&pool, hooks, None, now).await;
    }
    let working = dispatcher(&hub_pool, egress.clone());
    let mut ticks = Vec::new();
    let before = processor_ms();
    loop {
        let started = Instant::now();
        if working.tick(now).await == 0 {
            break;
        }
        ticks.push(started.elapsed());
    }
    let processor = processor_ms() - before;
    assert_eq!(unsent(&pool).await, 0);
    assert_eq!(server.bodies().len(), DUE, "each was sent once");
    let work: Duration = ticks.iter().sum();
    println!(
        "METRIC Notifications.work {:.1} ms",
        work.as_secs_f64() * 1000.0
    );
    println!("METRIC Notifications.ticks {} count", ticks.len());
    println!("METRIC Notifications.tick.p50 {:.2} ms", median_ms(ticks));
    println!("METRIC Notifications.cpu {processor:.0} ms");

    // The loop of the hub, as it runs.
    for _ in 0..DUE {
        queue(&pool, hooks, None, now).await;
    }
    let started = Instant::now();
    let running = tokio::spawn(dispatcher(&hub_pool, egress).run(Arc::new(SystemClock)));
    while unsent(&pool).await > 0 {
        assert!(started.elapsed() < Duration::from_mins(3), "never all sent");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let delivered = started.elapsed();
    running.abort();
    assert_eq!(server.bodies().len(), 2 * DUE, "each was sent once");
    println!(
        "METRIC Notifications.delivered {:.1} ms",
        delivered.as_secs_f64() * 1000.0
    );
}
