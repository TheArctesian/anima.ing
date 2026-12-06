mod revocation;
mod setup;

use chrono::{TimeDelta, Utc};
use daemon_core::wire::{
    DeviceGeneration, DeviceReport, DeviceStage, WorkReport, WorkState, WorkType,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{enqueue_in, leases, report_in, store, worker};
use crate::{
    clock::FixedClock,
    fleet::{
        device_leases::{EndReason, Stage},
        events::Operator,
    },
    ids::JobId,
    work::jobs::{Claimed, Reporting, State, store as job_store, trail::HUB_ADDRESS},
};
use setup::{MAC_A, MAC_B, RUNTIME, claim, inventory, node, operator, queue, report};

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn th133_catalogue_claim_and_same_attempt_receipts_fence_prepare_and_pinned_reclaim(
    pool: PgPool,
) {
    let now = Utc::now();
    let who = operator(&pool).await;
    let (scope, prepare) = queue(&pool, &who, now).await;
    let (first, second) = (node(MAC_A), node(MAC_B));
    let account = who.holder().account;
    let generation = DeviceGeneration::try_from(scope.generation).expect("first generation");
    sqlx::query(
        "INSERT INTO jobs.machines (device_id, switch, unclean, last_claim_at, types, kinds)
         VALUES ($1, 'on', false, $2, ARRAY['model_report'], ARRAY['model'])",
    )
    .bind(first)
    .bind(now)
    .execute(&pool)
    .await
    .expect("another K10 lane already advertised");
    inventory(&pool, first, RUNTIME, now - TimeDelta::hours(23)).await;
    inventory(
        &pool,
        second,
        "com.apple.CoreSimulator.SimRuntime.iOS-17-2",
        now,
    )
    .await;

    assert!(matches!(
        claim(&pool, (&who, first), (WorkType::DeviceReclaim, now)).await,
        Claimed::Nothing
    ));
    assert!(matches!(
        claim(&pool, (&who, second), (WorkType::DevicePrepare, now)).await,
        Claimed::Nothing
    ));
    let Claimed::Host(job) = claim(&pool, (&who, first), (WorkType::DevicePrepare, now)).await
    else {
        panic!("eligible worker must get preparation even with zero build slots");
    };
    assert_eq!(JobId::from(job.id), prepare);
    let offer: (String, Vec<String>, Vec<String>) =
        sqlx::query_as("SELECT switch, types, kinds FROM jobs.machines WHERE device_id = $1")
            .bind(first)
            .fetch_one(&pool)
            .await
            .expect("ordinary K10 offer");
    assert_eq!(
        offer,
        (
            "on".into(),
            vec!["model_report".into()],
            vec!["model".into()]
        )
    );
    let lease = scope.lease;
    let booting = report(
        (prepare, WorkState::Running),
        DeviceReport::Progress {
            lease,
            generation,
            stage: DeviceStage::Booting,
            estimate_seconds: Some(2),
        },
    );
    let ready = report(
        (prepare, WorkState::Done),
        DeviceReport::Ready { lease, generation },
    );
    let mut tx = pool.begin().await.expect("prepare report transaction");
    assert!(
        store::receipt(&mut tx, prepare, Uuid::now_v7().into())
            .await
            .expect("foreign receipt lookup")
            .is_none()
    );
    for (wrong_worker, wrong_receipt) in [
        (worker(account, second), booting.clone()),
        (
            worker(account, first),
            WorkReport {
                device: Some(DeviceReport::Progress {
                    lease,
                    generation: DeviceGeneration::try_from(2).expect("different generation"),
                    stage: DeviceStage::Booting,
                    estimate_seconds: None,
                }),
                ..booting.clone()
            },
        ),
        (
            worker(account, first),
            WorkReport {
                attempt: 2,
                ..booting.clone()
            },
        ),
    ] {
        assert_eq!(
            report_in(
                &mut tx,
                wrong_worker,
                &wrong_receipt,
                (HUB_ADDRESS, &FixedClock(now))
            )
            .await
            .expect("wrong holder"),
            Reporting::NotHolder
        );
    }
    for receipt in [&booting, &ready, &ready] {
        assert!(matches!(
            report_in(
                &mut tx,
                worker(account, first),
                receipt,
                (HUB_ADDRESS, &FixedClock(now))
            )
            .await
            .expect("progress or exact receipt"),
            Reporting::Reported(_)
        ));
    }
    assert_eq!(
        leases::edit_in(&mut tx, account, |book| book.ready(&who, scope, now))
            .await
            .expect("open lease")
            .expect("ready lease")
            .stage,
        Stage::Ready
    );
    leases::edit_in(&mut tx, account, |book| book.release(&who, scope, now))
        .await
        .expect("release transaction")
        .expect("release");
    let reclaim = enqueue_in(
        &mut tx,
        (account, scope),
        ((Operator::hub(), HUB_ADDRESS), now),
    )
    .await
    .expect("queue reclaim with the original worker");
    tx.commit().await.expect("commit ready and release");

    assert!(matches!(
        claim(&pool, (&who, second), (WorkType::DeviceReclaim, now)).await,
        Claimed::Nothing
    ));
    let Claimed::Host(job) = claim(&pool, (&who, first), (WorkType::DeviceReclaim, now)).await
    else {
        panic!("original worker must get the reclaim");
    };
    assert_eq!(JobId::from(job.id), reclaim);
    assert_eq!(
        job.parameters,
        json!({"lease": lease, "generation": generation})
    );
    let mut tx = pool.begin().await.expect("reclaim report transaction");
    let returning = report(
        (reclaim, WorkState::Running),
        DeviceReport::Progress {
            lease,
            generation,
            stage: DeviceStage::Reclaiming,
            estimate_seconds: None,
        },
    );
    let clean = report(
        (reclaim, WorkState::Done),
        DeviceReport::Clean { lease, generation },
    );
    for receipt in [&returning, &clean, &clean] {
        assert!(matches!(
            report_in(
                &mut tx,
                worker(account, first),
                receipt,
                (HUB_ADDRESS, &FixedClock(now))
            )
            .await
            .expect("reclaim receipt"),
            Reporting::Reported(_)
        ));
    }
    tx.commit().await.expect("commit reclaim");
}

#[sqlx::test(migrations = "./migrations")]
async fn th133_a_queue_wait_is_ended_with_no_worker_and_cannot_be_claimed_later(pool: PgPool) {
    let created = Utc::now();
    let who = operator(&pool).await;
    let (scope, prepare) = queue(&pool, &who, created).await;
    let ended_at = created + TimeDelta::minutes(10);
    let mut tx = pool.begin().await.expect("sweep transaction");
    assert_eq!(
        super::end_lost(&mut tx, ended_at)
            .await
            .expect("expire queue"),
        1
    );
    assert_eq!(
        super::end_lost(&mut tx, ended_at)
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
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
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
        super::end_lost(&mut tx, deadline)
            .await
            .expect("lost attempt"),
        1
    );
    assert_eq!(
        super::end_lost(&mut tx, deadline)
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
