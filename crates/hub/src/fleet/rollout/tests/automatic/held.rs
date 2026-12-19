//! OD-W74: while "Update automatically" is "Off", an open automatic rollout starts no new step.
//! Its started step ends as it would, and the rollout stays open. When the setting is on again,
//! the rollout goes on with its pace (ROL-047) and in its window (ROL-048). A rollout that a person
//! started is not held.

use chrono::{DateTime, TimeDelta, Utc, Weekday};
use chrono_tz::Tz;
use sqlx::PgPool;

use super::{
    Batch, NEW, fixture_device, hold_new, pass, push, rollouts, start_time, started, version,
};
use crate::fleet::rollout::{
    Automatically, Window,
    store::{self, Begun, Opening, Setting},
};

async fn set(pool: &PgPool, automatically: Automatically, window: Option<Window>) {
    let setting = Setting {
        automatically,
        window,
    };
    let mut conn = pool.acquire().await.unwrap();
    store::write(&mut conn, &setting).await.unwrap();
}

/// A window of 1 hour on each day that opens at the time of day of `opens`.
fn daily_from(opens: DateTime<Utc>) -> Window {
    Window {
        days: vec![
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ],
        start: opens.time(),
        hours: 1,
        time_zone: Tz::UTC,
    }
}

/// Machines 1 and 2 push at `at`: machine 1 says `first`, machine 2 still runs the old release.
/// Then one minute pass runs at `at`.
async fn pass_with(pool: &PgPool, first: Batch, at: DateTime<Utc>) {
    push(pool, fixture_device(1), first, at).await;
    push(pool, fixture_device(2), Batch::Before, at).await;
    pass(pool, at).await.unwrap();
}

/// The hub starts the automatic rollout of `NEW` to machines 1 and 2 at `start`, and its first
/// step of machine 1 alone.
async fn opened(pool: &PgPool, start: DateTime<Utc>) {
    hold_new(pool, start).await;
    pass_with(pool, Batch::Before, start).await;
    pass(pool, start).await.unwrap();
    let rollout = rollouts(pool).await.remove(0);
    assert!(rollout.automatic);
    assert_eq!(started(pool).await, [Some(start), None]);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn od_w74_off_during_the_first_hour_starts_no_step_and_the_started_step_ends_as_it_would(
    pool: PgPool,
) {
    let start = start_time();
    opened(&pool, start).await;
    set(&pool, Automatically::Off, None).await;
    let good = start + TimeDelta::minutes(5);
    pass_with(&pool, Batch::Installed, good).await;
    let rollout = rollouts(&pool).await.remove(0);
    assert_eq!(
        rollout.steps[0].good_at,
        Some(good),
        "the started step ends"
    );
    for at in [good + TimeDelta::hours(1), good + TimeDelta::hours(3)] {
        pass_with(&pool, Batch::Installed, at).await;
    }
    assert_eq!(
        started(&pool).await,
        [Some(start), None],
        "Off: no new step"
    );
    let open = rollouts(&pool).await.remove(0);
    assert_eq!(
        (open.finished_at, open.stopped_at, open.paused_at),
        (None, None, None),
        "the rollout stays open, so the operator can stop it or roll it back"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn od_w74_on_again_before_the_end_of_the_hour_keeps_the_pace_of_the_automatic_rollout(
    pool: PgPool,
) {
    let start = start_time();
    opened(&pool, start).await;
    let good = start + TimeDelta::minutes(5);
    pass_with(&pool, Batch::Installed, good).await;
    set(&pool, Automatically::Off, None).await;
    pass_with(&pool, Batch::Installed, good + TimeDelta::minutes(10)).await;
    set(&pool, Automatically::Machines, None).await;
    let due = good + TimeDelta::hours(1);
    for at in [good + TimeDelta::minutes(30), due - TimeDelta::seconds(1)] {
        pass_with(&pool, Batch::Installed, at).await;
    }
    assert_eq!(started(&pool).await, [Some(start), None], "before the hour");
    pass_with(&pool, Batch::Installed, due).await;
    assert_eq!(
        started(&pool).await,
        [Some(start), Some(due)],
        "at the hour"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn od_w74_on_again_outside_the_window_starts_the_held_step_only_in_the_window(pool: PgPool) {
    let start = start_time();
    opened(&pool, start).await;
    let good = start + TimeDelta::minutes(5);
    pass_with(&pool, Batch::Installed, good).await;
    set(&pool, Automatically::Off, None).await;
    let due = good + TimeDelta::hours(1);
    pass_with(&pool, Batch::Installed, due).await;
    let opens = due + TimeDelta::hours(2);
    set(
        &pool,
        Automatically::MachinesAndHub,
        Some(daily_from(opens)),
    )
    .await;
    for at in [due + TimeDelta::minutes(30), opens - TimeDelta::seconds(1)] {
        pass_with(&pool, Batch::Installed, at).await;
    }
    assert_eq!(
        started(&pool).await,
        [Some(start), None],
        "outside the window"
    );
    pass_with(&pool, Batch::Installed, opens).await;
    assert_eq!(
        started(&pool).await,
        [Some(start), Some(opens)],
        "in the window"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn od_w74_off_does_not_hold_a_rollout_that_a_person_started(pool: PgPool) {
    let start = start_time();
    hold_new(&pool, start).await;
    set(&pool, Automatically::Off, None).await;
    let steps = vec![vec![fixture_device(1)], vec![fixture_device(2)]];
    let pressed = Begun {
        version: version(NEW),
        automatic: false,
        first_device: Some(fixture_device(1)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let opening = store::begin(&mut tx, pressed, start).await.unwrap();
    assert!(matches!(opening, Opening::Opened(_)));
    tx.commit().await.unwrap();
    pass_with(&pool, Batch::Before, start).await;
    let good = start + TimeDelta::minutes(5);
    pass_with(&pool, Batch::Installed, good).await;
    let due = good + TimeDelta::minutes(10);
    pass_with(&pool, Batch::Installed, due).await;
    assert_eq!(started(&pool).await, [Some(start), Some(due)]);
}
