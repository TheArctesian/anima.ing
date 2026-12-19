//! ROL-047: an automatic rollout waits 1 hour after its first step is good, then 10 minutes after
//! each other good step. `progress::rol_047_...` proves the rule on a rollout that a test builds;
//! this test proves it through the store: the rollout that the hub starts is kept as automatic and
//! read back with the automatic pace, and each wait counts from the time that a pass kept.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::{Batch, fixture_device, hold_new, pass, push, rollouts, start_time, started};
use crate::ids::DeviceId;

/// Each machine pushes at `at` what it says now, so that it stays connected (ROL-039).
async fn still_there(pool: &PgPool, fleet: &[(DeviceId, Batch)], at: DateTime<Utc>) {
    for (device, batch) in fleet {
        push(pool, *device, *batch, at).await;
    }
}

/// The machine of step `index` passes its check at `good`: the next step does not start before
/// `wait` after that, and starts then. Gives the start of the next step.
async fn next_step_after(
    pool: &PgPool,
    fleet: &mut [(DeviceId, Batch)],
    (index, good): (usize, DateTime<Utc>),
    wait: TimeDelta,
) -> DateTime<Utc> {
    fleet[index].1 = Batch::Installed;
    still_there(pool, fleet, good).await;
    pass(pool, good).await.unwrap();
    let early = good + wait - TimeDelta::seconds(1);
    still_there(pool, fleet, early).await;
    pass(pool, early).await.unwrap();
    let next = index + 1;
    assert_eq!(started(pool).await[next], None, "step {next} before {wait}");
    let due = good + wait;
    pass(pool, due).await.unwrap();
    assert_eq!(
        started(pool).await[next],
        Some(due),
        "step {next} at {wait}"
    );
    due
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_047_an_automatic_rollout_waits_1_hour_after_its_first_good_step_and_10_minutes_after_the_next(
    pool: PgPool,
) {
    let machines = [1, 2, 3].map(fixture_device);
    let start = start_time();
    hold_new(&pool, start).await;
    let mut fleet = machines.map(|device| (device, Batch::Before));
    still_there(&pool, &fleet, start).await;
    pass(&pool, start).await.unwrap();
    let opened = rollouts(&pool).await.remove(0);
    assert!(opened.automatic, "the hub started it by itself");
    let steps: Vec<Vec<DeviceId>> = opened.steps.into_iter().map(|step| step.machines).collect();
    assert_eq!(steps, machines.map(|device| vec![device]));
    pass(&pool, start).await.unwrap();
    assert_eq!(started(&pool).await, [Some(start), None, None]);

    let first_good = start + TimeDelta::minutes(5);
    let second = next_step_after(&pool, &mut fleet, (0, first_good), TimeDelta::hours(1)).await;
    let second_good = second + TimeDelta::minutes(3);
    let third = next_step_after(&pool, &mut fleet, (1, second_good), TimeDelta::minutes(10)).await;
    assert_eq!(
        started(&pool).await,
        [Some(start), Some(second), Some(third)]
    );
}
