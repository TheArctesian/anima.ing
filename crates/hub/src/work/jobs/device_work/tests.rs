use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    Claim, DeviceGeneration, DeviceReport, DeviceStage, Free, Switch, WorkArchitecture, WorkKind,
    WorkOs, WorkReport, WorkState, WorkType,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{enqueue_in, leases, report_in, worker};
use crate::{
    fleet::{
        access::Scope,
        device_leases::{
            Caller, EndReason, Holder, HolderKind, Kind, LeaseScope, Platform, Request, Spec, Stage,
        },
        events::{Bus, Operator},
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, Claimed, Dispatch, Reporting, State, store, trail::HUB_ADDRESS},
};

const RUNTIME: &str = "com.apple.CoreSimulator.SimRuntime.iOS-18-2";
const SIMULATOR: &str = "com.apple.CoreSimulator.SimDeviceType.iPhone-16";
const MAC_A: &str = "0190a000-0000-7000-8002-00000000000a";
const MAC_B: &str = "0190a000-0000-7000-8002-00000000000b";

async fn operator(pool: &PgPool) -> Caller {
    let account = Uuid::now_v7().into();
    sqlx::query("INSERT INTO access.operators (id,username,password_hash,created_at) VALUES ($1,'device-test','fixture',now())")
        .bind(account).execute(pool).await.expect("test operator");
    Caller::authenticated(
        Holder {
            account,
            token: Uuid::now_v7().into(),
            kind: HolderKind::Login,
            name: None,
        },
        Scope::Write,
        false,
    )
    .expect("authenticated device operator")
}

async fn queue(pool: &PgPool, caller: &Caller, now: DateTime<Utc>) -> (LeaseScope, JobId) {
    let account = caller.holder().account;
    let request = Request {
        request_id: Uuid::now_v7(),
        platform: Platform::Ios,
        kind: Kind::Simulator,
        spec: Spec::IosSimulator {
            runtime: RUNTIME.into(),
            device_type: SIMULATOR.into(),
        },
    };
    let mut tx = pool.begin().await.expect("request transaction");
    let scope = leases::store::edit_in(&mut tx, account, |book| {
        Ok(book.request(caller, request, Uuid::now_v7(), now)?.scope)
    })
    .await
    .expect("request insert")
    .expect("lease request");
    let asker = (Operator::hub(), HUB_ADDRESS);
    let id = enqueue_in(&mut tx, (account, scope), (asker.clone(), now))
        .await
        .expect("prepare queue");
    assert_eq!(
        enqueue_in(&mut tx, (account, scope), (asker, now))
            .await
            .expect("replay"),
        id
    );
    tx.commit().await.expect("commit request");
    (scope, id)
}

async fn inventory(pool: &PgPool, node: DeviceId, runtime: &str, now: DateTime<Utc>) {
    let data = json!({
        "apple": {
            "simulatorRuntimes": {
                "state": "read",
                "entries": [{"identifier": runtime, "available": true, "version": "18.2"}]
            },
            "deviceTypes": {"state": "read", "entries": [{"identifier": SIMULATOR}]}
        },
        "android": {
            "sdkPackages": {"state": "missing"},
            "emulator": {"state": "missing"}
        }
    });
    sqlx::query(
        "INSERT INTO metrics.inventories (device_id,architecture,os,os_version,found_at,mobile_tools)
         VALUES ($1,'aarch64','macos','15.2',$2,$3)
         ON CONFLICT (device_id) DO UPDATE SET found_at=$2,mobile_tools=$3",
    )
    .bind(node).bind(now).bind(data).execute(pool).await.expect("catalogue");
}

async fn claim(
    pool: &PgPool,
    (caller, node): (&Caller, DeviceId),
    (kind, now): (WorkType, DateTime<Utc>),
) -> Claimed {
    let offered = Claim {
        build_recipes: None,
        device: node.into(),
        switch: Switch::Off,
        applications: Switch::Off,
        types: vec![kind],
        kinds: vec![WorkKind::Host],
        os: WorkOs::Macos,
        architecture: WorkArchitecture::Aarch64,
        free: Free {
            slots: 0,
            memory_bytes: 0,
            disk_bytes: 0,
        },
        holds: vec![],
        unclean: false,
    };
    let mut tx = pool.begin().await.expect("claim transaction");
    let answer = jobs::claim_in(
        &mut tx,
        &Bus::new(1),
        (node, "test-mac", &offered),
        (
            HUB_ADDRESS,
            now,
            Dispatch {
                device_account: Some(caller.holder().account),
                ..Default::default()
            },
        ),
    )
    .await
    .expect("claim response");
    tx.commit().await.expect("commit claimed work");
    answer
}

fn node(text: &str) -> DeviceId {
    Uuid::parse_str(text).expect("fixture device").into()
}

fn report((id, state): (JobId, WorkState), device: DeviceReport) -> WorkReport {
    WorkReport {
        id: id.into(),
        attempt: 1,
        state,
        log: None,
        result: None,
        progress: None,
        device: Some(device),
    }
}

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
        store::device_work::receipt(&mut tx, prepare, Uuid::now_v7().into())
            .await
            .expect("foreign receipt lookup")
            .is_none()
    );
    for (wrong_worker, wrong_receipt) in [
        (worker(account, second), booting.clone()),
        (
            worker(account, first),
            WorkReport {
                attempt: 2,
                ..booting.clone()
            },
        ),
    ] {
        assert_eq!(
            report_in(&mut tx, wrong_worker, &wrong_receipt, (HUB_ADDRESS, now))
                .await
                .expect("wrong holder"),
            Reporting::NotHolder
        );
    }
    for receipt in [&booting, &ready, &ready] {
        assert!(matches!(
            report_in(&mut tx, worker(account, first), receipt, (HUB_ADDRESS, now))
                .await
                .expect("progress or exact receipt"),
            Reporting::Reported(_)
        ));
    }
    assert_eq!(
        leases::store::edit_in(&mut tx, account, |book| book.ready(&who, scope, now))
            .await
            .expect("open lease")
            .expect("ready lease")
            .stage,
        Stage::Ready
    );
    leases::store::edit_in(&mut tx, account, |book| book.release(&who, scope, now))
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
            report_in(&mut tx, worker(account, first), receipt, (HUB_ADDRESS, now))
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
    let ended = store::job_locked(&mut tx, prepare)
        .await
        .expect("queue record")
        .expect("known job");
    assert_eq!(ended.state, State::Failed);
    assert_eq!(ended.attempt, 0);
    let lease = leases::store::edit_in(&mut tx, who.holder().account, |book| {
        book.inspect(&who, scope.lease, ended_at)
    })
    .await
    .expect("load lease")
    .expect("inspect lease");
    assert_eq!(lease.end.expect("ended lease").reason, EndReason::NoWorker);
    tx.commit().await.expect("commit expiry");
}
