//! ROL-048: an automatic rollout starts a step only in the window of the setting; a rollout that a
//! person started is not held by the window.

use chrono::{DateTime, TimeDelta, Utc, Weekday};
use chrono_tz::Tz;
use sqlx::PgPool;

use super::{
    Batch, NEW, fixture_device, hold_new, pass, push, rollouts, start_time, started, version,
};
use crate::fleet::rollout::{
    Window,
    store::{self, Automatically, Begun, Opening, Setting},
};

/// "Machines", with a window of 1 hour each day that opens at the time of day of `opens`.
async fn window_from(pool: &PgPool, opens: DateTime<Utc>) {
    let setting = Setting {
        automatically: Automatically::Machines,
        window: Some(Window {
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
        }),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::write(&mut conn, &setting).await.unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_048_an_automatic_rollout_starts_no_step_outside_the_window_and_starts_it_inside(
    pool: PgPool,
) {
    let outside = start_time();
    let opens = outside + TimeDelta::hours(2);
    window_from(&pool, opens).await;
    hold_new(&pool, outside).await;
    for at in [
        outside,
        outside + TimeDelta::seconds(30),
        opens - TimeDelta::seconds(1),
    ] {
        push(&pool, fixture_device(1), Batch::Before, at).await;
        pass(&pool, at).await.unwrap();
    }
    let waiting = rollouts(&pool).await;
    assert_eq!(waiting.len(), 1);
    assert!(waiting[0].automatic);
    assert_eq!(started(&pool).await, [None], "outside the window");
    push(&pool, fixture_device(1), Batch::Before, opens).await;
    pass(&pool, opens).await.unwrap();
    assert_eq!(started(&pool).await, [Some(opens)], "in the window");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_048_a_rollout_that_a_person_started_starts_its_step_outside_the_window(pool: PgPool) {
    let outside = start_time();
    window_from(&pool, outside + TimeDelta::hours(2)).await;
    hold_new(&pool, outside).await;
    push(&pool, fixture_device(1), Batch::Before, outside).await;
    let steps = vec![vec![fixture_device(1)]];
    let pressed = Begun {
        version: version(NEW),
        automatic: false,
        first_device: Some(fixture_device(1)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let opening = store::begin(&mut tx, pressed, outside).await.unwrap();
    assert!(matches!(opening, Opening::Opened(_)));
    tx.commit().await.unwrap();
    pass(&pool, outside).await.unwrap();
    assert_eq!(started(&pool).await, [Some(outside)]);
}
