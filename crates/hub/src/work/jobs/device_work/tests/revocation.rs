use chrono::Utc;
use daemon_core::wire::{DeviceGeneration, DeviceReport, DeviceStage, WorkState, WorkType};
use sqlx::PgPool;

use super::setup::{MAC_A, RUNTIME, claim, inventory, node, operator, queue, report};
use crate::{
    clock::FixedClock,
    fleet::device_leases::{self as leases, Caller, EndReason, Stage},
    work::jobs::{Claimed, Reporting, State, device_work, store, trail::HUB_ADDRESS},
};

async fn revoke(pool: &PgPool, caller: &Caller) {
    sqlx::query("DELETE FROM access.api_tokens WHERE id = $1")
        .bind(caller.holder().token)
        .execute(pool)
        .await
        .expect("revoke the persisted token");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn th134_revoked_holder_never_gets_a_queued_prepare_attempt(pool: PgPool) {
    let now = Utc::now();
    let holder = operator(&pool).await;
    let (scope, job) = queue(&pool, &holder, now).await;
    let mac = node(MAC_A);
    inventory(&pool, mac, RUNTIME, now).await;
    revoke(&pool, &holder).await;
    assert!(matches!(
        claim(&pool, (&holder, mac), (WorkType::DevicePrepare, now)).await,
        Claimed::Nothing
    ));
    let mut tx = pool.begin().await.expect("revocation observation");
    let result = store::job_locked(&mut tx, job)
        .await
        .expect("queue record")
        .expect("job");
    assert_eq!(result.state, State::Failed);
    assert_eq!(result.attempt, 0);
    let view = leases::edit_in(&mut tx, holder.holder().account, |book| {
        book.inspect(&holder, scope.lease, now)
    })
    .await
    .expect("stored lease")
    .expect("inspection");
    assert_eq!(
        view.end.expect("ended lease").reason,
        EndReason::TokenRevoked
    );
    tx.commit().await.expect("commit observation");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn th134_revoke_between_claim_and_first_permit_denies_work_and_preserves_cleanup(
    pool: PgPool,
) {
    let now = Utc::now();
    let holder = operator(&pool).await;
    let account = holder.holder().account;
    let (scope, job) = queue(&pool, &holder, now).await;
    let mac = node(MAC_A);
    inventory(&pool, mac, RUNTIME, now).await;
    assert!(matches!(
        claim(&pool, (&holder, mac), (WorkType::DevicePrepare, now)).await,
        Claimed::Host(_)
    ));
    revoke(&pool, &holder).await;

    let mut tx = pool.begin().await.expect("pending authorization");
    let permit = report(
        (job, WorkState::Running),
        DeviceReport::Progress {
            lease: scope.lease,
            generation: DeviceGeneration::try_from(scope.generation).expect("positive generation"),
            stage: DeviceStage::Provisioning,
            estimate_seconds: None,
        },
    );
    assert_eq!(
        device_work::report_in(
            &mut tx,
            device_work::worker(account, mac),
            &permit,
            (HUB_ADDRESS, &FixedClock(now))
        )
        .await
        .expect("device authorization answer"),
        Reporting::NotHolder
    );
    let view = leases::edit_in(&mut tx, account, |book| {
        book.inspect(&holder, scope.lease, now)
    })
    .await
    .expect("stored lease")
    .expect("inspection");
    assert_eq!(view.stage, Stage::Releasing);
    tx.commit().await.expect("commit revoke and cleanup job");
    assert!(matches!(
        claim(&pool, (&holder, mac), (WorkType::DeviceReclaim, now)).await,
        Claimed::Host(_)
    ));
}
