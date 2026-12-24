//! The `Connected` check of a hosted hub (HMD-047, R-143), and the link families of `/metrics`
//! for the devices of the hub that are on the link (LNK-019).

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::checks::{self, OwnCheck, exposition_router},
    ids::DeviceId,
    link_counts,
    status::Status,
};
use axum::{body::Body, http::Request};
use chrono::{SecondsFormat, Utc};
use http_body_util::BodyExt as _;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt as _;

use super::{
    control::{FakeLink, KEY, ok},
    hub_device::{DEADLINE, Home},
};

/// `docker-host` and `ollama` of the K6 fixtures.
const LAPTOP: &str = "0190a000-0000-7000-8002-000000000002";
const DESKTOP: &str = "0190a000-0000-7000-8002-000000000003";

fn two_computers() -> String {
    let device = |name: &str, address: &str| {
        json!({
            "key": KEY, "fingerprint": "1a2b3c4d", "name": name, "address": address,
            "permitted": "2030-05-05T12:00:00Z", "expires": "2030-08-03T12:00:00Z",
            "streams": 0, "path": "direct",
        })
    };
    let mut laptop = device("laptop", "fd41:4e49:4d41::7");
    laptop["seen"] = json!(Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true));
    laptop["streams"] = json!(1);
    ok(&json!([laptop, device("desktop", "fd41:4e49:4d41::8")]))
}

async fn set_host(pool: &PgPool, id: &str, host: &str) {
    sqlx::query("update devices.devices set host = $2 where id = $1::uuid")
        .bind(id)
        .bind(host)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn hmd_047_a_hosted_hub_reports_a_connected_computer_of_its_link_as_up(pool: PgPool) {
    let (laptop, desktop): (DeviceId, DeviceId) =
        (LAPTOP.parse().unwrap(), DESKTOP.parse().unwrap());
    set_host(&pool, LAPTOP, "fd41:4e49:4d41::7").await;
    set_host(&pool, DESKTOP, "fd41:4e49:4d41::8").await;
    let link = FakeLink::start(|_| two_computers());
    let home = Home::new(&pool).await;

    let mut hub = home.start_hosted_beside(&link.path);
    let started = Instant::now();
    let check = loop {
        let found = checks::own::find(&pool, laptop, OwnCheck::Connected).await;
        let status = checks::device_status(&pool, laptop, Utc::now()).await;
        if let (Some(check), Status::Up) = (found.unwrap(), status.unwrap()) {
            break check;
        }
        assert!(hub.runs(), "the hub stopped");
        assert!(started.elapsed() < DEADLINE, "not before the deadline");
        tokio::time::sleep(Duration::from_millis(100)).await;
    };

    let stored = checks::get(&pool, check).await.unwrap();
    assert_eq!(stored.name, "Connected");
    assert!(stored.push_token.is_some(), "a PUSH check");
    let of_laptop = checks::for_device(&pool, laptop).await.unwrap();
    assert_eq!(of_laptop.len(), 1);
    let of_desktop = checks::for_device(&pool, desktop).await.unwrap();
    assert_eq!(of_desktop.len(), 0);
    assert_eq!(link.changes(), Vec::<serde_json::Value>::new());
    assert_eq!(link.requests()[0], json!({ "verb": "devices.list" }));
}

async fn metrics(pool: &PgPool, link: Option<std::path::PathBuf>) -> String {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(Utc::now()));
    let router = exposition_router(pool.clone(), clock, link.map(link_counts));
    let request = Request::get("/metrics").body(Body::empty()).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn lnk_019_the_metrics_give_the_path_and_the_bytes_of_each_device_on_the_link(pool: PgPool) {
    set_host(&pool, LAPTOP, "fd41:4e49:4d41::7").await;
    set_host(&pool, DESKTOP, "fd41:4e49:4d41::8").await;
    let link = FakeLink::start(|_| {
        let device = |address: &str, path: &str| {
            json!({
                "key": KEY, "fingerprint": "1a2b3c4d", "name": "laptop", "address": address,
                "permitted": "2030-05-05T12:00:00Z", "expires": "2030-08-03T12:00:00Z",
                "streams": 0, "path": path,
            })
        };
        let mut laptop = device("fd41:4e49:4d41::7", "relayed");
        laptop["sent"] = json!(9_007_199_254_740_993_u64);
        laptop["received"] = json!(2048);
        // The desktop's link is older: it gives no bytes. The third device is not in the hub.
        ok(&json!([
            laptop,
            device("fd41:4e49:4d41::8", "direct"),
            device("fd41:4e49:4d41::9", "direct")
        ]))
    });

    let text = metrics(&pool, Some(link.path.clone())).await;
    let lines = |family: &str| -> Vec<String> {
        let prefix = format!("{family}{{");
        let found = text.lines().filter(|line| line.starts_with(&prefix));
        found.map(str::to_owned).collect()
    };
    let laptop = format!(r#"device_id="{LAPTOP}""#);
    let desktop = format!(r#"device_id="{DESKTOP}""#);
    let path = lines("anima_link_device_path");
    assert_eq!(path.len(), 2, "{text}");
    assert!(
        path[0].contains(&laptop) && path[0].ends_with("} 2"),
        "{text}"
    );
    assert!(
        path[1].contains(&desktop) && path[1].ends_with("} 1"),
        "{text}"
    );
    let sent = lines("anima_link_device_sent_bytes_total");
    assert_eq!(sent.len(), 1, "{text}");
    assert!(
        sent[0].contains(&laptop) && sent[0].ends_with("} 9007199254740993"),
        "{text}"
    );
    assert_eq!(
        lines("anima_link_device_received_bytes_total").len(),
        1,
        "{text}"
    );
    assert!(
        text.contains("# TYPE anima_link_device_sent_bytes_total counter"),
        "{text}"
    );
    assert!(
        !text.contains("fd41:"),
        "no label holds the link address: {text}"
    );

    // A hub with no link, and a link that does not answer, give the families with no sample.
    for link in [None, Some(link.path.with_file_name("none.sock"))] {
        let text = metrics(&pool, link).await;
        assert!(
            text.contains("# TYPE anima_link_device_path gauge"),
            "{text}"
        );
        assert!(!text.contains("anima_link_device_path{"), "{text}");
        assert!(text.contains("anima_device_status{"), "{text}");
    }
}
