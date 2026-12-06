use chrono::{DateTime, Utc};
use daemon_core::wire::{WorkOs, WorkType};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::setup::{MAC_A, claim_on, node, operator, queue_request};
use crate::{
    fleet::device_leases::{Kind, Platform, Request, Spec},
    ids::{DeviceId, JobId},
    work::jobs::Claimed,
};

const LINUX: &str = "0190a000-0000-7000-8002-000000000002";
const IMAGE: &str = "system-images;android-36;google_apis;x86_64";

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

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn th133_android_requires_an_exact_linux_capability_and_installed_image(pool: PgPool) {
    let now = Utc::now();
    let holder = operator(&pool).await;
    let request = Request {
        request_id: Uuid::now_v7(),
        platform: Platform::Android,
        kind: Kind::Emulator,
        spec: Spec::AndroidEmulator {
            image: IMAGE.into(),
            device_type: "pixel_6".into(),
        },
    };
    let (_, prepare) = queue_request(&pool, &holder, (request, now)).await;
    let (mac, linux) = (node(MAC_A), node(LINUX));
    tools(&pool, mac, (WorkOs::Macos, IMAGE), now).await;
    tools(
        &pool,
        linux,
        (WorkOs::Linux, "system-images;android-35;google_apis;x86_64"),
        now,
    )
    .await;
    let prepare_type = WorkType::DevicePrepare;
    assert!(matches!(
        claim_on(&pool, (&holder, mac), (prepare_type, WorkOs::Macos, now)).await,
        Claimed::Nothing
    ));
    assert!(matches!(
        claim_on(&pool, (&holder, linux), (prepare_type, WorkOs::Linux, now)).await,
        Claimed::Nothing
    ));
    tools(&pool, linux, (WorkOs::Linux, IMAGE), now).await;
    assert!(matches!(
        claim_on(
            &pool,
            (&holder, linux),
            (WorkType::DeviceReclaim, WorkOs::Linux, now)
        )
        .await,
        Claimed::Nothing
    ));
    let Claimed::Host(job) =
        claim_on(&pool, (&holder, linux), (prepare_type, WorkOs::Linux, now)).await
    else {
        panic!("eligible Linux adapter must receive its exact installed Android image");
    };
    assert_eq!(JobId::from(job.id), prepare);
    assert_eq!(job.parameters["spec"]["image"], IMAGE);
}
