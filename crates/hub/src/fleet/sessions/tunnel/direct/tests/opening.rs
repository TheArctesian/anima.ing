//! From the client's request to the picture (K4 Section 15.2).

use session_relay::{
    Cause, ClientReport, Desktop, Detail, GatewayLag,
    control::{FromDevice, FromHub},
};
use sqlx::PgPool;

use super::bench::{ADDRESS, CLIENT, VNC_PASSWORD, bench, move_shown};
use crate::fleet::{
    events::process_log,
    sessions::{
        LiveQuality,
        tests::fixture::{Capture, docker_host, ended, ended_once, stored_text},
    },
};

const NOT_A_TICKET: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn drs_008_a_direct_session_gets_its_credential_and_is_recorded(pool: PgPool) {
    let bench = bench(&pool).await;
    let (mut shown, open) = bench.opened().await;
    assert_eq!(open.port, 5900);
    assert_eq!(open.policy.desktop, Desktop::Vnc);
    assert!(open.policy.transfer.copy && open.policy.transfer.paste);
    assert_eq!((open.display.width, open.display.height), (1280, 800));
    assert_eq!(open.values_here().get("password"), Some(VNC_PASSWORD));

    shown.says(FromDevice::Opened).await;
    shown
        .says(FromDevice::Client(ClientReport {
            hub_round_trip_ms: Some(31),
            frames: 30,
            dropped_frames: 1,
            bytes: 90_000,
        }))
        .await;
    shown
        .says(FromDevice::Lag(GatewayLag {
            round_trip_ms: 33,
            processing_ms: 4,
        }))
        .await;
    let heard = loop {
        match bench.live.quality(bench.session) {
            Some(heard) if heard.numbers.gateway_round_trip_ms.is_some() => break heard,
            _ => tokio::task::yield_now().await,
        }
    };
    let LiveQuality {
        numbers, direct, ..
    } = heard;
    assert!(direct);
    assert_eq!(numbers.hub_round_trip_ms, Some(31.0));

    shown.ends(Cause::OperatorClosed, Detail::Plain).await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", CLIENT);
    assert!(shown.hears().await.is_none());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_5_a_token_that_is_wrong_gets_403_and_no_credential(pool: PgPool) {
    let bench = bench(&pool).await;
    let mut shown = bench.offered().await;
    shown.redeems(NOT_A_TICKET).await;
    assert_eq!(shown.hears_refusal().await, 403);
    assert!(shown.hears().await.is_none());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn sec_011_a_device_that_moved_after_the_offer_gets_no_credential(pool: PgPool) {
    let bench = bench(&pool).await;
    let mut shown = bench.offered().await;
    move_shown(&pool, "fd41:4e49:4d41::77").await;
    shown.redeems(&bench.token).await;
    assert_eq!(shown.hears_refusal().await, 503);
    ended_once(
        &ended(&pool, bench.session).await,
        "gateway_error",
        "warning",
        CLIENT,
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn drs_009_the_shown_device_gets_the_rules_as_they_are_when_the_client_comes(pool: PgPool) {
    let bench = bench(&pool).await;
    let mut shown = bench.offered().await;
    sqlx::query("update devices.devices set transfer_copy = false where id = $1")
        .bind(docker_host())
        .execute(&pool)
        .await
        .unwrap();
    shown.redeems(&bench.token).await;
    let Some(FromHub::Open(open)) = shown.hears().await else {
        panic!("the hub opens the session");
    };
    assert!(!open.policy.transfer.copy && open.policy.transfer.paste);
    assert_eq!(open.values_here().get("disable-copy"), Some("true"));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn lnk_008_log_007_no_address_ticket_or_credential_is_kept(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    // As in the log test of the tunnel: a second dispatcher makes each callsite ask all of them.
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    tracing::info!("lnk_008 capture marker");

    let bench = bench(&pool).await;
    let (mut shown, _open) = bench.opened().await;
    // A line out of its order, so the hub writes a warning.
    shown
        .says(FromDevice::Offer {
            address: zeroize::Zeroizing::new(ADDRESS.to_owned()),
        })
        .await;
    ended(&pool, bench.session).await;

    let log = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("lnk_008 capture marker"), "{log}");
    let kept = stored_text(&pool).await;
    for secret in [ADDRESS, bench.token.as_str(), VNC_PASSWORD] {
        assert!(!log.contains(secret), "{secret} in the log");
        assert!(!kept.contains(secret), "{secret} in the database");
    }
}
