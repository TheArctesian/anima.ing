//! One open rollout at a time (ROL-022, ROL-050): the check and the insert of a start are in one
//! transaction, and the indexes of migration 0940 refuse the second of two starts at once. A hold,
//! a stop and a rollback forget what the hub told (ROL-027, ROL-028), and the read of the release
//! host keeps what its table can hold (R-908 item 3). These tests need PostgreSQL.

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchUpdate;
use serde_json::json;
use sqlx::PgPool;

use super::{NEW, OLD, device, version};
use crate::{
    fleet::{
        builds::Version,
        rollout::{
            Target,
            release::Wanted,
            store::{self, Arrival, Begun, HostRead, Mark, Opening},
        },
    },
    ids::DeviceId,
};

/// Starts a rollout of `text` to one machine and commits it when it opened.
async fn start(pool: PgPool, text: &str, automatic: bool, now: DateTime<Utc>) -> Opening {
    let steps = vec![vec![device(1)]];
    let begun = Begun {
        version: version(text),
        automatic,
        first_device: Some(device(1)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let opening = store::begin(&mut tx, begun, now).await.unwrap();
    if let Opening::Opened(_) = opening {
        tx.commit().await.unwrap();
    }
    opening
}

async fn rollouts(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM rollout.rollouts")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_022_a_start_while_a_rollout_is_open_is_refused(pool: PgPool) {
    let now = Utc::now();
    assert!(matches!(
        start(pool.clone(), "0.3.0", false, now).await,
        Opening::Opened(_)
    ));
    assert_eq!(
        start(pool.clone(), "0.3.1", false, now).await,
        Opening::OneInProgress
    );
    assert_eq!(
        start(pool.clone(), "0.3.1", true, now).await,
        Opening::OneInProgress,
        "the automatic start never races a press"
    );
    assert_eq!(rollouts(&pool).await, 1);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_022_of_starts_at_the_same_moment_one_opens_a_rollout(pool: PgPool) {
    let now = Utc::now();
    let starts = (0..4).map(|index| {
        let pool = pool.clone();
        tokio::spawn(async move { start(pool, "0.3.0", index % 2 == 0, now).await })
    });
    let mut opened = 0;
    for started in starts.collect::<Vec<_>>() {
        match started.await.unwrap() {
            Opening::Opened(_) => opened += 1,
            Opening::OneInProgress | Opening::AutomaticDone => {}
        }
    }
    assert_eq!(opened, 1);
    assert_eq!(rollouts(&pool).await, 1);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn rol_050_the_hub_starts_one_automatic_rollout_for_each_version(pool: PgPool) {
    let now = Utc::now();
    let Opening::Opened(first) = start(pool.clone(), "0.3.0", true, now).await else {
        panic!("the first automatic rollout opens");
    };
    let mut conn = pool.acquire().await.unwrap();
    store::mark(&mut conn, first, Mark::Finished, now)
        .await
        .unwrap();
    drop(conn);
    assert_eq!(
        start(pool.clone(), "0.3.0", true, now).await,
        Opening::AutomaticDone
    );
    assert!(
        matches!(
            start(pool.clone(), "0.3.0", false, now).await,
            Opening::Opened(_)
        ),
        "a press may start the same version again"
    );
}

/// A device of the devices fixture: a row of `rollout.machines` needs its device.
fn fixture_device(number: u8) -> DeviceId {
    format!("0190a000-0000-7000-8002-0000000000{number:02}")
        .parse()
        .unwrap()
}

/// `device` runs 0.2.3 and said an `update` member, and the hub told it 0.3.0.
async fn told_new(pool: &PgPool, device: DeviceId, now: DateTime<Utc>) {
    let update: BatchUpdate =
        serde_json::from_value(json!({ "target": "linux-x86_64", "switch": "on", "busy": false }))
            .unwrap();
    let arrival = Arrival {
        installed: Some(OLD),
        anima_os: false,
        update: Some(&update),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::record(&mut conn, device, arrival, now)
        .await
        .unwrap();
    drop(conn);
    store::told(pool, device, (Some(version(NEW)), false, false), now)
        .await
        .unwrap();
}

async fn told_of(pool: &PgPool, number: u8) -> Option<Version> {
    let recorded = store::machine(pool, fixture_device(number)).await.unwrap();
    recorded.unwrap().told
}

/// U11 final pass H8 (ROL-028): no route serves a held machine the version that it was told.
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_028_a_hold_forgets_the_version_that_the_hub_told(pool: PgPool) {
    let now = Utc::now();
    told_new(&pool, fixture_device(1), now).await;
    let mut conn = pool.acquire().await.unwrap();
    store::hold(&mut conn, fixture_device(1), true)
        .await
        .unwrap();
    drop(conn);
    assert_eq!(told_of(&pool, 1).await, None);
}

/// U11 final pass H8 (ROL-027): a stop and a rollback forget the version of the rollout that the
/// hub told its machines; the next push tells again from the rules.
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_027_a_stop_and_a_rollback_forget_the_version_told_to_the_machines_of_the_rollout(
    pool: PgPool,
) {
    let now = Utc::now();
    for mark in [Mark::Stopped, Mark::RolledBack] {
        let steps = vec![vec![fixture_device(1)], vec![fixture_device(2)]];
        let begun = Begun {
            version: version(NEW),
            automatic: false,
            first_device: Some(fixture_device(1)),
            steps: &steps,
        };
        let mut tx = pool.begin().await.unwrap();
        let Opening::Opened(id) = store::begin(&mut tx, begun, now).await.unwrap() else {
            panic!("the rollout opens");
        };
        tx.commit().await.unwrap();
        for number in 1..=3 {
            told_new(&pool, fixture_device(number), now).await;
        }
        let mut conn = pool.acquire().await.unwrap();
        store::mark(&mut conn, id, mark, now).await.unwrap();
        drop(conn);
        assert_eq!(told_of(&pool, 1).await, None, "{mark:?}");
        assert_eq!(told_of(&pool, 2).await, None, "{mark:?}");
        assert_eq!(
            told_of(&pool, 3).await,
            Some(version(NEW)),
            "a machine out of the rollout: {mark:?}"
        );
    }
}

/// U11 final pass H10b (R-908 item 3): the read keeps the first 256 missing releases, the most that
/// `rollout.setting.read_missing` holds, so a fleet that needs more does not fail each read.
#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn r_908_a_read_keeps_at_most_256_missing_releases(pool: PgPool) {
    let missing: Vec<Wanted> = (0..300)
        .map(|patch| Wanted {
            version: version(&format!("0.1.{patch}")),
            target: Target::LinuxX8664,
        })
        .collect();
    let read = HostRead {
        at: Utc::now(),
        fault: None,
        missing: missing.clone(),
    };
    store::write_read(&pool, read).await.unwrap();
    let (_, kept) = store::read(&pool).await.unwrap();
    assert_eq!(kept.unwrap().missing, missing[..256]);
}
