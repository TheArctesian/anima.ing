use chrono::{TimeDelta, Utc};
use daemon_core::wire::{DeviceGeneration, DeviceReport, WorkState, WorkType};
use sqlx::PgPool;

use super::setup::{MAC_A, MAC_B, RUNTIME, claim, inventory, node, operator, queue, report};
use crate::{
    clock::FixedClock,
    fleet::device_leases::{self as leases, EndReason, Stage},
    work::jobs::{
        Claimed, Reporting, State,
        device_work::{self, report_in, worker},
        store as job_store,
        trail::HUB_ADDRESS,
    },
};

#[sqlx::test(migrations = "./migrations")]
async fn th133_a_queue_wait_is_ended_with_no_worker_and_cannot_be_claimed_later(pool: PgPool) {
    let created = Utc::now();
    let who = operator(&pool).await;
    let (scope, prepare) = queue(&pool, &who, created).await;
    let ended_at = created + TimeDelta::minutes(10);
    let mut tx = pool.begin().await.expect("sweep transaction");
    assert_eq!(
        device_work::end_lost(&mut tx, ended_at)
            .await
            .expect("expire queue"),
        1
    );
    assert_eq!(
        device_work::end_lost(&mut tx, ended_at)
            .await
            .expect("already expired"),
        0
    );
    let ended = job_store::job_locked(&mut tx, prepare)
        .await
        .expect("queue record")
        .expect("known job");
    assert_eq!(ended.state, State::Failed);
    assert_eq!(ended.attempt, 0);
    let lease = leases::edit_in(&mut tx, who.holder().account, |book| {
        book.inspect(&who, scope.lease, ended_at)
    })
    .await
    .expect("load lease")
    .expect("inspect lease");
    assert_eq!(lease.end.expect("ended lease").reason, EndReason::NoWorker);
    tx.commit().await.expect("commit expiry");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn th133_lost_prepare_attempt_never_publishes_ready_and_leaves_exact_reclaim(pool: PgPool) {
    let now = Utc::now();
    let who = operator(&pool).await;
    let (scope, prepare) = queue(&pool, &who, now).await;
    let account = who.holder().account;
    let first = node(MAC_A);
    inventory(&pool, first, RUNTIME, now).await;
    assert!(matches!(
        claim(&pool, (&who, first), (WorkType::DevicePrepare, now)).await,
        Claimed::Host(_)
    ));

    let deadline = now + TimeDelta::seconds(90);
    let ready = report(
        (prepare, WorkState::Done),
        DeviceReport::Ready {
            lease: scope.lease,
            generation: DeviceGeneration::try_from(scope.generation).expect("positive generation"),
        },
    );
    let mut tx = pool.begin().await.expect("expiry transaction");
    assert_eq!(
        report_in(
            &mut tx,
            worker(account, first),
            &ready,
            (HUB_ADDRESS, &FixedClock(deadline))
        )
        .await
        .expect("late receipt"),
        Reporting::NotHolder
    );
    assert_eq!(
        device_work::end_lost(&mut tx, deadline)
            .await
            .expect("lost attempt"),
        1
    );
    assert_eq!(
        device_work::end_lost(&mut tx, deadline)
            .await
            .expect("no duplicate reclaim"),
        0
    );
    let view = leases::edit_in(&mut tx, account, |book| {
        book.inspect(&who, scope.lease, deadline)
    })
    .await
    .expect("lease after attempted effect")
    .expect("known lease");
    assert_eq!(view.stage, Stage::Releasing);
    tx.commit().await.expect("commit loss plus enqueue reclaim");

    assert!(matches!(
        claim(
            &pool,
            (&who, node(MAC_B)),
            (WorkType::DeviceReclaim, deadline)
        )
        .await,
        Claimed::Nothing
    ));
    assert!(matches!(
        claim(&pool, (&who, first), (WorkType::DeviceReclaim, deadline)).await,
        Claimed::Host(_)
    ));
}
