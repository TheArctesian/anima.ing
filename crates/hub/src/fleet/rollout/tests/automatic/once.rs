//! ROL-050: a rollout of a release that stopped does not start again by itself. After the operator
//! stops the automatic rollout or rolls it back, the later passes start no second automatic
//! rollout of the version and succeed, also when more rollouts are newer than the 20 that
//! `store::newest` reads. A rollout that a person started and stopped keeps the hub from starting
//! the version by itself in the same way.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::{
    Batch, NEW, automatic_of_new, fixture_device, hold_new, pass, push, rollouts, start_time,
    version,
};
use crate::{
    fleet::rollout::store::{self, Begun, Mark, Opening},
    ids::RolloutId,
};

/// The machine of the rollouts of these tests. It still runs the old release, and stays
/// connected, so that each pass could plan a rollout of the new release to it.
const MACHINE: u8 = 1;

/// More rollouts than `store::newest` reads.
const NEWER: u8 = 21;

/// Keeps a rollout of `text` to one machine that a person started at `at`; no rollout is open.
async fn pressed(pool: &PgPool, text: &str, at: DateTime<Utc>) -> RolloutId {
    let steps = vec![vec![fixture_device(2)]];
    let begun = Begun {
        version: version(text),
        automatic: false,
        first_device: Some(fixture_device(2)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let Opening::Opened(id) = store::begin(&mut tx, begun, at).await.unwrap() else {
        panic!("no rollout is open");
    };
    tx.commit().await.unwrap();
    id
}

/// Changes where the rollout `id` is at `at`, as the operator or its end does (ROL-027).
async fn marked(pool: &PgPool, id: RolloutId, mark: Mark, at: DateTime<Utc>) {
    let mut conn = pool.acquire().await.unwrap();
    store::mark(&mut conn, id, mark, at).await.unwrap();
}

/// `NEWER` rollouts of other releases that persons started after `after` and that finished.
async fn newer_rollouts(pool: &PgPool, after: DateTime<Utc>) {
    for patch in 0..NEWER {
        let at = after + TimeDelta::seconds(i64::from(patch) + 1);
        let id = pressed(pool, &format!("0.2.{patch}"), at).await;
        marked(pool, id, Mark::Finished, at).await;
    }
}

/// The passes of 2 minutes from `from`: each one succeeds.
async fn later_passes(pool: &PgPool, from: DateTime<Utc>) {
    for half_minutes in 0..4 {
        let at = from + TimeDelta::seconds(30 * half_minutes);
        push(pool, fixture_device(MACHINE), Batch::Before, at).await;
        if let Err(error) = pass(pool, at).await {
            panic!("a pass after the stop failed: {error:?}");
        }
    }
}

/// The automatic rollout of `NEW` halted at its one machine, which rolled back (ROL-027).
async fn halted(pool: &PgPool, start: DateTime<Utc>) -> RolloutId {
    let machine = fixture_device(MACHINE);
    push(pool, machine, Batch::Before, start).await;
    hold_new(pool, start).await;
    pass(pool, start).await.unwrap();
    pass(pool, start).await.unwrap();
    let back = start + TimeDelta::minutes(4);
    push(pool, machine, Batch::RolledBack, back).await;
    pass(pool, back).await.unwrap();
    let rollout = rollouts(pool).await.remove(0);
    assert!(rollout.automatic);
    assert_eq!(rollout.stopped_for, Some(machine));
    rollout.id
}

/// After `mark` of the operator, no pass starts the version again, before and after the rollout
/// falls out of the newest 20.
async fn ended_by_the_operator(pool: PgPool, mark: Mark) {
    let start = start_time();
    let id = halted(&pool, start).await;
    marked(&pool, id, mark, start + TimeDelta::minutes(5)).await;
    later_passes(&pool, start + TimeDelta::minutes(6)).await;
    assert_eq!(automatic_of_new(&pool).await, (1, 1), "{mark:?}");
    newer_rollouts(&pool, start + TimeDelta::minutes(10)).await;
    let read = rollouts(&pool).await;
    assert!(read.iter().all(|rollout| rollout.id != id));
    later_passes(&pool, start + TimeDelta::minutes(20)).await;
    assert_eq!(
        automatic_of_new(&pool).await,
        (1, 1),
        "{mark:?}, with {NEWER} newer rollouts"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_050_after_the_operator_stops_a_halted_automatic_rollout_its_version_does_not_start_again(
    pool: PgPool,
) {
    ended_by_the_operator(pool, Mark::Stopped).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_050_after_the_operator_rolls_back_a_halted_automatic_rollout_its_version_does_not_start_again(
    pool: PgPool,
) {
    ended_by_the_operator(pool, Mark::RolledBack).await;
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_050_a_rollout_of_the_version_that_a_person_stopped_keeps_the_hub_from_starting_it(
    pool: PgPool,
) {
    let start = start_time();
    push(&pool, fixture_device(MACHINE), Batch::Before, start).await;
    hold_new(&pool, start).await;
    let id = pressed(&pool, NEW, start).await;
    marked(&pool, id, Mark::Stopped, start + TimeDelta::minutes(1)).await;
    later_passes(&pool, start + TimeDelta::minutes(2)).await;
    assert_eq!(automatic_of_new(&pool).await, (0, 0));
    newer_rollouts(&pool, start + TimeDelta::minutes(10)).await;
    later_passes(&pool, start + TimeDelta::minutes(20)).await;
    assert_eq!(
        automatic_of_new(&pool).await,
        (0, 0),
        "with {NEWER} newer rollouts"
    );
}
