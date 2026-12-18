//! ROL-050, R-908 item 1: an automatic rollout that halts at a machine sends a notification. The
//! update check of the machine goes Down, and the notifications come from its observations. In
//! these tests the push that carries the rollback reports nothing to the check, so that only the
//! report of the halt can put it Down (the report of the push is `push::reported`).

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::{Batch, fixture_device, hold_new, pass, push, rollouts, start_time, started};
use crate::{
    fleet::{
        events::Bus,
        rollout::push::{CheckNote, follow},
    },
    ids::DeviceId,
};

/// The status of the update check of `device`; `None` when it has none.
async fn update_check(pool: &PgPool, device: DeviceId) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM checks.checks WHERE device_id = $1 AND type = 'update'")
        .bind(device)
        .fetch_optional(pool)
        .await
        .unwrap()
}

/// The daemon of `device` has its update check, as its push keeps it, and the automatic rollout
/// of the release started its first step, on `device`, at `start`.
async fn first_step_started(pool: &PgPool, device: DeviceId, start: DateTime<Utc>) {
    push(pool, device, Batch::Before, start).await;
    let note = CheckNote {
        device,
        updates_itself: true,
        report: None,
    };
    follow((pool, &Bus::new(4)), note, start).await.unwrap();
    hold_new(pool, start).await;
    pass(pool, start).await.unwrap();
    pass(pool, start).await.unwrap();
    assert_eq!(started(pool).await, [Some(start)]);
    assert!(rollouts(pool).await[0].automatic);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_050_an_automatic_rollout_that_halts_at_a_machine_puts_its_update_check_down(
    pool: PgPool,
) {
    let machine = fixture_device(1);
    let start = start_time();
    first_step_started(&pool, machine, start).await;
    assert_eq!(
        update_check(&pool, machine).await.as_deref(),
        Some("unknown")
    );
    let back = start + TimeDelta::minutes(4);
    push(&pool, machine, Batch::RolledBack, back).await;
    pass(&pool, back).await.unwrap();
    assert_eq!(rollouts(&pool).await[0].stopped_for, Some(machine));
    assert_eq!(update_check(&pool, machine).await.as_deref(), Some("down"));
}
