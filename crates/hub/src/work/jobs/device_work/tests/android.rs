use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{AndroidEmulatorOffer, AndroidEmulatorOffers, WorkOs, WorkType};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    super::{android_offers, enqueue_in, leases},
    setup::{claim_on, claim_with_offers, node, operator, queue_request},
};
use crate::{
    fleet::{
        device_leases::{Caller, Kind, Platform, Request, Spec},
        events::Operator,
    },
    ids::{DeviceId, JobId},
    work::jobs::{Claimed, Error, trail::HUB_ADDRESS},
};

const LINUX: &str = "0190a000-0000-7000-8002-000000000002";
const PROFILE: &str = "pixel_6";
const IMAGE: &str = "system-images;android-36;google_apis;x86_64";
const OTHER_IMAGE: &str = "system-images;android-35;google_apis;x86_64";

async fn tools(pool: &PgPool, node: DeviceId, (system, image): (WorkOs, &str), now: DateTime<Utc>) {
    let data = json!({
        "apple": {
            "simulatorRuntimes": {"state": "missing"},
            "deviceTypes": {"state": "missing"}
        },
        "android": {
            "sdkPackages": {"state": "read", "entries": [{"path": image, "revision": "2"}]},
            "emulator": {"state": "read", "version": "36.5.0"}
        }
    });
    sqlx::query(
        "INSERT INTO metrics.inventories (device_id,architecture,os,os_version,found_at,mobile_tools)
         VALUES ($1,'x86_64',$2,'15',$3,$4)
         ON CONFLICT (device_id) DO UPDATE SET found_at=$3,mobile_tools=$4",
    )
    .bind(node)
    .bind(system.as_str())
    .bind(now)
    .bind(data)
    .execute(pool)
    .await
    .expect("accepted Android catalogue");
}

fn request(profile: &str) -> Request {
    Request {
        request_id: Uuid::now_v7(),
        platform: Platform::Android,
        kind: Kind::Emulator,
        spec: Spec::AndroidEmulator {
            image: IMAGE.into(),
            device_type: profile.into(),
        },
    }
}

fn reported(profile: &str) -> AndroidEmulatorOffers {
    AndroidEmulatorOffers::try_from(vec![AndroidEmulatorOffer {
        image: IMAGE.into(),
        device_type: profile.into(),
    }])
    .expect("valid offer")
}

async fn refuse_request(pool: &PgPool, holder: &Caller, profile: &str, now: DateTime<Utc>) {
    let account = holder.holder().account;
    let mut tx = pool.begin().await.expect("request transaction");
    let scope = leases::edit_in(&mut tx, account, |book| {
        Ok(book
            .request(holder, request(profile), Uuid::now_v7(), now)?
            .scope)
    })
    .await
    .expect("request write")
    .expect("valid lease request");
    assert!(matches!(
        enqueue_in(
            &mut tx,
            (account, scope),
            ((Operator::hub(), HUB_ADDRESS), now)
        )
        .await,
        Err(Error::Invalid(_)),
    ));
    tx.rollback().await.expect("no refused lease persisted");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn th133_android_requires_an_exact_current_offer_at_both_gates(pool: PgPool) {
    let now = DateTime::from_timestamp_micros(Utc::now().timestamp_micros()).unwrap();
    let holder = operator(&pool).await;
    let linux = node(LINUX);
    let placement = (WorkType::DevicePrepare, WorkOs::Linux, now);
    tools(&pool, linux, (WorkOs::Linux, IMAGE), now).await;
    refuse_request(&pool, &holder, PROFILE, now).await;
    assert!(matches!(
        claim_with_offers(&pool, (&holder, linux), placement, Some(reported(PROFILE))).await,
        Claimed::Nothing
    ));
    let account = holder.holder().account;
    let offers = android_offers::list(&mut pool.acquire().await.unwrap(), account, now)
        .await
        .unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].image, IMAGE);
    assert_eq!(offers[0].device_type, PROFILE);
    assert_eq!(offers[0].expires_at, now + TimeDelta::seconds(90));
    refuse_request(&pool, &holder, "pixel_7", now).await;
    refuse_request(&pool, &holder, PROFILE, now + TimeDelta::seconds(90)).await;
    let (_, prepare) = queue_request(&pool, &holder, (request(PROFILE), now)).await;
    assert!(matches!(
        claim_on(&pool, (&holder, linux), placement).await,
        Claimed::Nothing
    ));
    assert!(
        android_offers::list(&mut pool.acquire().await.unwrap(), account, now)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        claim_with_offers(
            &pool,
            (&holder, linux),
            placement,
            Some(reported("pixel_7"))
        )
        .await,
        Claimed::Nothing
    ));
    tools(&pool, linux, (WorkOs::Linux, OTHER_IMAGE), now).await;
    assert!(matches!(
        claim_with_offers(&pool, (&holder, linux), placement, Some(reported(PROFILE))).await,
        Claimed::Nothing
    ));
    tools(&pool, linux, (WorkOs::Linux, IMAGE), now).await;
    let Claimed::Host(job) =
        claim_with_offers(&pool, (&holder, linux), placement, Some(reported(PROFILE))).await
    else {
        panic!("eligible Linux adapter must receive only the exact offered Android pair");
    };
    assert_eq!(JobId::from(job.id), prepare);
    assert_eq!(job.parameters["spec"]["image"], IMAGE);
    assert_eq!(job.parameters["spec"]["device_type"], PROFILE);
}
