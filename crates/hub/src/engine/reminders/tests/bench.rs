//! The time of the sweep of a minute with 200 rules, 50 places, 30 days of firings and a day of
//! positions, when one new position came in: 80 rules of a time, 60 of a place, 40 of an event and
//! 20 of a threshold. Then a sweep that reads the whole day, and the minute with a year of positions.
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --lib reminders::tests::bench -- --ignored --nocapture`

use std::{process::Command, time::Instant};

use chrono::TimeDelta;
use sqlx::PgPool;

use super::*;
use crate::engine::{
    locations::{self, NewSample, Origin, Seal},
    sealing_keys::SealingKeys,
};

const RULES: u128 = 200;
const PLACES: u128 = 50;
const FIRST_PLACE: u128 = 0x0190_a000_0000_7000_9200_0000_0000_0000;
/// A phone that records each 86 seconds.
const DAY: i32 = 1000;
const MINUTES: i32 = 60;

fn trigger(n: u128) -> Trigger {
    let hour = u32::try_from(n % 24).unwrap();
    match n % 10 {
        0..=3 => daily((hour, 30), Vec::new(), Tz::Europe__Amsterdam),
        4..=6 => Trigger::Place {
            place: PlaceId::from(Uuid::from_u128(FIRST_PLACE + n % PLACES)),
            on: if n.is_multiple_of(2) {
                Crossing::Arrive
            } else {
                Crossing::Leave
            },
        },
        7 | 8 => Trigger::SourceEvent {
            source: "check".to_owned(),
            kind: "error".to_owned(),
            contains: Some(format!("web-{n}")),
        },
        _ => Trigger::Threshold {
            key: format!("strava.distance_{n}"),
            is: Comparison::Below,
            value: 10.0,
        },
    }
}

/// The rules, the places, and two firings that were sent on each of the 30 days before `now`.
async fn seed(pool: &PgPool, now: DateTime<Utc>) {
    for n in 0..RULES {
        let one = Rule {
            id: ReminderRuleId::from(Uuid::from_u128(1 + n)),
            name: format!("Rule {n}"),
            ..rule(trigger(n))
        };
        add(pool, one).await;
    }
    sqlx::query(
        "insert into places.place \
         (id, name, latitude, longitude, radius_m, category, icon, created_at, updated_at) \
         select ('0190a000-0000-7000-9200-' || lpad(to_hex(n), 12, '0'))::uuid, 'Place ' || n, \
         52 + n * 0.01, 4.0, 100, 'home', 'house', $1, $1 from generate_series(0, $2 - 1) n",
    )
    .bind(now)
    .bind(i32::try_from(PLACES).unwrap())
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into reminders.firing (id, rule_id, revision, subject, text, class, state, \
         due_at, sent_at) select gen_random_uuid(), r.id, r.revision, 'seeded:' || n, r.message, \
         'C', 'sent', at, at from reminders.rule r, generate_series(1, 60) n, \
         lateral (select $1 - n * interval '12 hours' as at) t",
    )
    .bind(now)
    .execute(pool)
    .await
    .unwrap();
}

/// Position `n` of a walk that is at each place for some positions.
fn position(n: i32, observed: DateTime<Utc>) -> NewSample {
    NewSample {
        key: format!("fix-{n}"),
        observed_at: Some(observed),
        position: Position {
            latitude: Some(52.0 + f64::from(n / 4 % 100) * 0.005),
            longitude: Some(4.0),
            accuracy_m: Some(10.0),
            altitude_m: Some(3.0),
            speed_mps: Some(1.4),
        },
    }
}

async fn record(pool: &PgPool, seal: &Seal, sample: NewSample) {
    let received = sample.observed_at.unwrap();
    let origin = Origin {
        provider: Provider::OwnTracks,
        account: "phone".to_owned(),
    };
    let mut conn = pool.acquire().await.unwrap();
    locations::store_samples(&mut conn, seal, (&origin, &[sample]), received)
        .await
        .unwrap();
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

/// `MINUTES` sweeps from `from` on, a minute apart, each with one new position; prints the median.
async fn minutes(
    pool: &PgPool,
    reading: &Reading,
    (from, first): (DateTime<Utc>, i32),
    name: &str,
) {
    let mut samples = Vec::new();
    let mut changes = 0;
    let before = processor_ms();
    for minute in 0..MINUTES {
        let now = from + TimeDelta::minutes(minute.into());
        let fix = position(first + minute, now - TimeDelta::seconds(20));
        record(pool, &reading.seal, fix).await;
        let started = Instant::now();
        let swept = sweep(pool, reading, now).await.unwrap();
        samples.push(started.elapsed());
        changes += swept.place_changes;
    }
    let processor = (processor_ms() - before) / f64::from(MINUTES);
    assert!(changes > 0, "the walk crosses places");
    samples.sort_unstable();
    let median = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    println!("METRIC {name}.p50 {median:.2} ms");
    println!("METRIC {name}.cpu {processor:.2} ms");
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
#[ignore = "a benchmark; run it alone and in release form"]
async fn rem_002_bench_the_sweep_of_a_minute_with_200_rules(pool: PgPool) {
    let folder = tempfile::tempdir().unwrap();
    let keys = SealingKeys::open(Some(folder.path()), b"credential").unwrap();
    let reading = Reading {
        seal: Seal::new(keys),
        extensions: Vec::new(),
        sources: crate::engine::sources::Registry::new(Vec::new(), Vec::new()),
    };
    let now = at("2026-11-19T12:00:00Z");
    seed(&pool, now).await;
    // The first sweep fires the missed time of each time rule, and starts to read the positions here.
    let day_before = now - TimeDelta::days(1);
    record(&pool, &reading.seal, position(0, day_before)).await;
    sweep(&pool, &reading, day_before + TimeDelta::seconds(1))
        .await
        .unwrap();
    for n in 1..DAY {
        let observed = day_before + TimeDelta::seconds(i64::from(n) * 86);
        record(&pool, &reading.seal, position(n, observed)).await;
    }
    sqlx::query("analyze").execute(&pool).await.unwrap();

    let started = Instant::now();
    let day = sweep(&pool, &reading, now).await.unwrap();
    let whole_day = started.elapsed().as_secs_f64() * 1000.0;
    assert!(day.place_changes > 100, "{day:?}");
    println!("METRIC ReminderSweep.whole_day {whole_day:.1} ms");

    let next = now + TimeDelta::minutes(1);
    minutes(&pool, &reading, (next, DAY), "ReminderSweep").await;

    // A year of positions that were read before: 365,000 rows of the same size.
    sqlx::query(
        "insert into locations.sample \
         (id, provider, account, sample_key, observed_at, received_at, sealed) \
         select gen_random_uuid(), provider, account, sample_key || ':' || day, \
         observed_at - day * interval '1 day', received_at - day * interval '1 day', sealed \
         from locations.sample, generate_series(2, 366) day where received_at < $1",
    )
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("analyze").execute(&pool).await.unwrap();
    let later = next + TimeDelta::minutes(MINUTES.into());
    minutes(
        &pool,
        &reading,
        (later, DAY + MINUTES),
        "ReminderSweep.year",
    )
    .await;
}
