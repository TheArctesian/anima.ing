//! How a direct session ends at the hub (K4 Section 15.2, D-9).

use chrono::TimeDelta;
use session_relay::{
    Cause, ClientReport, Detail,
    control::{FromDevice, FromHub},
};
use sqlx::PgPool;

use super::bench::{Bench, CLIENT, Shown, bench};
use crate::fleet::sessions::{
    Actor,
    tests::fixture::{address, ended, ended_once, now, operator},
};

const DEVICE_LOST: &str =
    "The connection to the shown device failed, so the hub closed the session.";

fn end_session(bench: &Bench) {
    let by = Actor {
        operator: operator(),
        client: address("10.10.0.80"),
        at: now() + TimeDelta::seconds(5),
    };
    bench.live.end_by(bench.session, &by);
}

async fn playing(bench: &Bench) -> Shown {
    let (mut shown, _open) = bench.opened().await;
    shown.says(FromDevice::Opened).await;
    shown
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_5_end_session_reaches_the_shown_device_and_names_who_asked(pool: PgPool) {
    let bench = bench(&pool).await;
    let mut shown = playing(&bench).await;
    end_session(&bench);
    assert!(matches!(
        shown.hears().await,
        Some(FromHub::End {
            cause: Cause::OperatorClosed
        })
    ));
    shown.ends(Cause::OperatorClosed, Detail::Signalled).await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", "10.10.0.80");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_5_a_device_that_says_nothing_does_not_hold_end_session(pool: PgPool) {
    let bench = bench(&pool).await;
    let _shown = playing(&bench).await;
    end_session(&bench);
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", "10.10.0.80");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_5_a_control_stream_that_closes_ends_the_session(pool: PgPool) {
    let bench = bench(&pool).await;
    drop(playing(&bench).await);
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "gateway_error", "warning", CLIENT);
    assert_eq!(ended.events[0].3, DEVICE_LOST);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_2_a_report_before_the_picture_is_out_of_its_order(pool: PgPool) {
    let bench = bench(&pool).await;
    let (mut shown, _open) = bench.opened().await;
    shown
        .says(FromDevice::Client(ClientReport {
            hub_round_trip_ms: None,
            frames: 0,
            dropped_frames: 0,
            bytes: 0,
        }))
        .await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "gateway_error", "warning", CLIENT);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_2_a_client_that_left_before_the_picture_is_recorded_so(pool: PgPool) {
    let bench = bench(&pool).await;
    let (mut shown, _open) = bench.opened().await;
    shown.ends(Cause::OperatorClosed, Detail::Plain).await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "operator", "info", CLIENT);
    assert_eq!(
        ended.events[0].3,
        "The client left before the VNC session opened."
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_2_a_gateway_that_does_not_open_has_the_words_of_the_hub(pool: PgPool) {
    let bench = bench(&pool).await;
    let (mut shown, _open) = bench.opened().await;
    shown.ends(Cause::GatewayError, Detail::Plain).await;
    let ended = ended(&pool, bench.session).await;
    ended_once(&ended, "gateway_error", "warning", CLIENT);
    assert_eq!(
        ended.events[0].3,
        "The gateway did not open the VNC session."
    );
}
