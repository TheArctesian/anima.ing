use chrono::{DateTime, Utc};
use daemon_core::wire::{
    AndroidEmulatorOffers, Claim, DeviceReport, Free, Switch, WorkArchitecture, WorkKind, WorkOs,
    WorkReport, WorkState, WorkType,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::{enqueue_in, leases};
use crate::{
    clock::FixedClock,
    fleet::{
        access::Scope,
        device_leases::{Caller, Holder, HolderKind, Kind, LeaseScope, Platform, Request, Spec},
        events::{Bus, Operator},
    },
    ids::{DeviceId, JobId},
    work::jobs::{self, Claimed, Dispatch, trail::HUB_ADDRESS},
};

pub(super) const RUNTIME: &str = "com.apple.CoreSimulator.SimRuntime.iOS-18-2";
const SIMULATOR: &str = "com.apple.CoreSimulator.SimDeviceType.iPhone-16";
pub(super) const MAC_A: &str = "0190a000-0000-7000-8002-00000000000a";
pub(super) const MAC_B: &str = "0190a000-0000-7000-8002-00000000000b";

pub(super) async fn operator(pool: &PgPool) -> Caller {
    let account = Uuid::now_v7().into();
    sqlx::query("INSERT INTO access.operators (id,username,password_hash,created_at) VALUES ($1,'device-test','fixture',now())")
        .bind(account).execute(pool).await.expect("test operator");
    let token = Uuid::now_v7().into();
    sqlx::query(
        "INSERT INTO access.api_tokens (id,operator_id,token_hash,kind,scope,expires_at,created_at,last_used_at)
         VALUES ($1,$2,$3,'login','write',$4,$5,$5)",
    )
    .bind(token)
    .bind(account)
    .bind(vec![17_u8; 32])
    .bind(Utc::now() + chrono::TimeDelta::hours(1))
    .bind(Utc::now())
    .execute(pool)
    .await
    .expect("stored operator login");
    Caller::authenticated(
        Holder {
            account,
            token,
            kind: HolderKind::Login,
            name: None,
        },
        Scope::Write,
        false,
    )
    .expect("authenticated device operator")
}

pub(super) async fn queue(
    pool: &PgPool,
    caller: &Caller,
    now: DateTime<Utc>,
) -> (LeaseScope, JobId) {
    let request = Request {
        request_id: Uuid::now_v7(),
        platform: Platform::Ios,
        kind: Kind::Simulator,
        spec: Spec::IosSimulator {
            runtime: RUNTIME.into(),
            device_type: SIMULATOR.into(),
        },
    };
    queue_request(pool, caller, (request, now)).await
}

pub(super) async fn queue_request(
    pool: &PgPool,
    caller: &Caller,
    (request, now): (Request, DateTime<Utc>),
) -> (LeaseScope, JobId) {
    let account = caller.holder().account;
    let mut tx = pool.begin().await.expect("request transaction");
    let scope = leases::edit_in(&mut tx, account, |book| {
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

pub(super) async fn inventory(pool: &PgPool, node: DeviceId, runtime: &str, now: DateTime<Utc>) {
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

pub(super) async fn claim(
    pool: &PgPool,
    (caller, node): (&Caller, DeviceId),
    (kind, now): (WorkType, DateTime<Utc>),
) -> Claimed {
    claim_on(pool, (caller, node), (kind, WorkOs::Macos, now)).await
}

pub(super) async fn claim_on(
    pool: &PgPool,
    (caller, node): (&Caller, DeviceId),
    (kind, system, now): (WorkType, WorkOs, DateTime<Utc>),
) -> Claimed {
    claim_with_offers(pool, (caller, node), (kind, system, now), None).await
}

pub(super) async fn claim_with_offers(
    pool: &PgPool,
    (caller, node): (&Caller, DeviceId),
    (kind, system, now): (WorkType, WorkOs, DateTime<Utc>),
    android_emulator_offers: Option<AndroidEmulatorOffers>,
) -> Claimed {
    let offered = Claim {
        android_emulator_offers,
        build_recipes: None,
        device: node.into(),
        switch: Switch::Off,
        applications: Switch::Off,
        types: vec![kind],
        kinds: vec![WorkKind::Host],
        os: system,
        architecture: match system {
            WorkOs::Linux => WorkArchitecture::X86_64,
            WorkOs::Macos => WorkArchitecture::Aarch64,
        },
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
                device: Some((caller.holder().account, &FixedClock(now))),
                ..Default::default()
            },
        ),
    )
    .await
    .expect("claim response");
    tx.commit().await.expect("commit claimed work");
    answer
}

pub(super) fn node(text: &str) -> DeviceId {
    Uuid::parse_str(text).expect("fixture device").into()
}

pub(super) fn report((id, state): (JobId, WorkState), device: DeviceReport) -> WorkReport {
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
