mod android;
mod expiry;
mod revocation;
mod setup;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    DeviceGeneration, DeviceReport, DeviceStage, WorkReport, WorkState, WorkType,
};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{enqueue_in, leases, report_in, store, worker};
use crate::{
    clock::FixedClock,
    fleet::{
        device_leases::{Caller, LeaseScope, Stage, Worker},
        events::Operator,
    },
    ids::JobId,
    work::jobs::{Claimed, Reporting, trail::HUB_ADDRESS},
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
    claim_prepare(&pool, &who, (prepare, now)).await;
    let reclaim = complete_prepare(&pool, &who, (scope, prepare, now)).await;
    complete_reclaim(&pool, &who, (scope, reclaim, now)).await;
}

async fn claim_prepare(pool: &PgPool, who: &Caller, (prepare, now): (JobId, DateTime<Utc>)) {
    let (first, second) = (node(MAC_A), node(MAC_B));
    sqlx::query(
        "INSERT INTO jobs.machines (device_id, switch, unclean, last_claim_at, types, kinds)
         VALUES ($1, 'on', false, $2, ARRAY['model_report'], ARRAY['model'])",
    )
    .bind(first)
    .bind(now)
    .execute(pool)
    .await
    .expect("another K10 lane already advertised");
    inventory(pool, first, RUNTIME, now - TimeDelta::hours(23)).await;
    inventory(
        pool,
        second,
        "com.apple.CoreSimulator.SimRuntime.iOS-17-2",
        now,
    )
    .await;

    assert!(matches!(
        claim(pool, (who, first), (WorkType::DeviceReclaim, now)).await,
        Claimed::Nothing
    ));
    assert!(matches!(
        claim(pool, (who, second), (WorkType::DevicePrepare, now)).await,
        Claimed::Nothing
    ));
    let Claimed::Host(job) = claim(pool, (who, first), (WorkType::DevicePrepare, now)).await else {
        panic!("eligible worker must get preparation even with zero build slots");
    };
    assert_eq!(JobId::from(job.id), prepare);
    let offer: (String, Vec<String>, Vec<String>) =
        sqlx::query_as("SELECT switch, types, kinds FROM jobs.machines WHERE device_id = $1")
            .bind(first)
            .fetch_one(pool)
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
}

async fn complete_prepare(
    pool: &PgPool,
    who: &Caller,
    (scope, prepare, now): (LeaseScope, JobId, DateTime<Utc>),
) -> JobId {
    let account = who.holder().account;
    let first = worker(account, node(MAC_A));
    let lease = scope.lease;
    let generation = DeviceGeneration::try_from(scope.generation).expect("first generation");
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
    deny_foreign_attempts(&mut tx, first, &booting, (scope, prepare, now)).await;
    confirm(&mut tx, first, [&booting, &ready, &ready], now).await;
    assert_eq!(
        leases::edit_in(&mut tx, account, |book| book.ready(who, scope, now))
            .await
            .expect("open lease")
            .expect("ready lease")
            .stage,
        Stage::Ready
    );
    leases::edit_in(&mut tx, account, |book| book.release(who, scope, now))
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
    reclaim
}

async fn deny_foreign_attempts(
    conn: &mut PgConnection,
    first: Worker,
    booting: &WorkReport,
    (scope, prepare, now): (LeaseScope, JobId, DateTime<Utc>),
) {
    assert!(
        store::receipt(conn, prepare, Uuid::now_v7().into())
            .await
            .expect("foreign receipt lookup")
            .is_none()
    );
    for (wrong_worker, wrong_receipt) in [
        (worker(first.account, node(MAC_B)), booting.clone()),
        (
            first,
            WorkReport {
                device: Some(DeviceReport::Progress {
                    lease: scope.lease,
                    generation: DeviceGeneration::try_from(2).expect("different generation"),
                    stage: DeviceStage::Booting,
                    estimate_seconds: None,
                }),
                ..booting.clone()
            },
        ),
        (
            first,
            WorkReport {
                attempt: 2,
                ..booting.clone()
            },
        ),
    ] {
        assert_eq!(
            report_in(
                conn,
                wrong_worker,
                &wrong_receipt,
                (HUB_ADDRESS, &FixedClock(now))
            )
            .await
            .expect("wrong holder"),
            Reporting::NotHolder
        );
    }
}

async fn complete_reclaim(
    pool: &PgPool,
    who: &Caller,
    (scope, reclaim, now): (LeaseScope, JobId, DateTime<Utc>),
) {
    let (first, second) = (node(MAC_A), node(MAC_B));
    let lease = scope.lease;
    let generation = DeviceGeneration::try_from(scope.generation).expect("same generation");
    assert!(matches!(
        claim(pool, (who, second), (WorkType::DeviceReclaim, now)).await,
        Claimed::Nothing
    ));
    let Claimed::Host(job) = claim(pool, (who, first), (WorkType::DeviceReclaim, now)).await else {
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
    confirm(
        &mut tx,
        worker(who.holder().account, first),
        [&returning, &clean, &clean],
        now,
    )
    .await;
    tx.commit().await.expect("commit reclaim");
}

async fn confirm(
    conn: &mut PgConnection,
    worker: Worker,
    receipts: [&WorkReport; 3],
    now: DateTime<Utc>,
) {
    for receipt in receipts {
        assert!(matches!(
            report_in(conn, worker, receipt, (HUB_ADDRESS, &FixedClock(now)))
                .await
                .expect("progress or exact receipt"),
            Reporting::Reported(_)
        ));
    }
}
