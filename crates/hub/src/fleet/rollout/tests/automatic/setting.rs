//! ROL-046: with "Update automatically" set to "Off" the hub starts no rollout by itself, and with
//! "Machines" it starts one. The default "Machines and hub" acts as "Machines" for the daemons
//! (OD-ROL-29, decided A); `review::f4_an_automatic_start_writes_its_audit_entry_and_its_event`
//! proves that the default starts one.

use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    Batch, NEW, automatic_of_new, fixture_device, hold_new, pass, push, rollouts, start_time,
};
use crate::fleet::rollout::{
    Automatically,
    store::{self, Setting},
};

async fn set(pool: &PgPool, automatically: Automatically) {
    let setting = Setting {
        automatically,
        window: None,
    };
    let mut conn = pool.acquire().await.unwrap();
    store::write(&mut conn, &setting).await.unwrap();
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_046_with_off_the_hub_starts_no_rollout_by_itself_and_with_machines_it_starts_one(
    pool: PgPool,
) {
    let now = start_time();
    hold_new(&pool, now).await;
    set(&pool, Automatically::Off).await;
    for seconds in [0, 30, 60] {
        let at = now + TimeDelta::seconds(seconds);
        push(&pool, fixture_device(1), Batch::Before, at).await;
        pass(&pool, at).await.unwrap();
    }
    assert!(
        rollouts(&pool).await.is_empty(),
        "Off: the hub holds a release of its own version, and starts nothing"
    );
    assert_eq!(automatic_of_new(&pool).await, (0, 0));

    set(&pool, Automatically::Machines).await;
    let at = now + TimeDelta::seconds(90);
    push(&pool, fixture_device(1), Batch::Before, at).await;
    pass(&pool, at).await.unwrap();
    let started = rollouts(&pool).await;
    assert_eq!(started.len(), 1, "Machines");
    assert!(started[0].automatic);
    assert_eq!(started[0].version.to_string(), NEW);
    assert_eq!(started[0].steps.len(), 1);
    assert_eq!(
        automatic_of_new(&pool).await,
        (1, 1),
        "one automatic rollout with its audit entry"
    );
}
