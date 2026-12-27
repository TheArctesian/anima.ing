//! What the hub keeps of the quality of a live session, and its summary at the end (RA-067,
//! CMD-043).

use session_relay::{ClientReport, GatewayLag, Session as _};

use super::tickets::{CLIENT, client, issue, issued_at, session};
use crate::fleet::sessions::{Live, Presented, QualityNumbers, quality::Quality};

const fn report(round_trip: Option<u32>, frames: u32) -> ClientReport {
    ClientReport {
        hub_round_trip_ms: round_trip,
        frames,
        dropped_frames: 1,
        bytes: 1000,
    }
}

const LAG: GatewayLag = GatewayLag {
    round_trip_ms: 40,
    processing_ms: 10,
};

#[test]
fn ra_067_nothing_heard_gives_no_summary() {
    assert_eq!(Quality::default().summary(), None);
}

#[test]
fn ra_067_the_newest_numbers_are_those_of_the_last_report() {
    let mut quality = Quality::default();
    quality.hear_client(report(Some(30), 20));
    quality.hear_client(report(None, 25));
    quality.hear_gateway(LAG);
    let newest = QualityNumbers {
        hub_round_trip_ms: None,
        gateway_round_trip_ms: Some(40.0),
        processing_lag_ms: Some(10.0),
        frames_per_second: Some(25.0),
        dropped_frames_per_second: Some(1.0),
        bytes_per_second: Some(1000.0),
        reports: 2,
    };
    assert_eq!(quality.newest(), newest);
}

#[test]
fn cmd_043_the_summary_is_the_mean_of_each_number_that_its_source_gave() {
    let mut quality = Quality::default();
    quality.hear_client(report(Some(30), 20));
    quality.hear_client(report(None, 25));
    quality.hear_client(report(Some(50), 30));
    let summary = quality.summary().expect("three reports");
    assert_eq!(summary.hub_round_trip_ms, Some(40.0));
    assert_eq!(summary.frames_per_second, Some(25.0));
    assert_eq!(summary.gateway_round_trip_ms, None);
    assert_eq!(summary.processing_lag_ms, None);
    assert_eq!(summary.reports, 3);
}

#[test]
fn cmd_043_a_gateway_lag_alone_gives_a_summary_with_no_client_number() {
    let mut quality = Quality::default();
    quality.hear_gateway(LAG);
    let summary = quality.summary().expect("one lag");
    assert_eq!(summary.gateway_round_trip_ms, Some(40.0));
    assert_eq!(summary.frames_per_second, None);
    assert_eq!(summary.reports, 0);
}

#[test]
fn ra_067_the_numbers_of_a_tunnel_are_live_until_it_closes() {
    let live = Live::default();
    let text = issue(&live, 1, 4);
    let tunnel = live
        .redeem(Presented::terminal(&text, client(CLIENT)), issued_at())
        .unwrap()
        .tunnel;
    assert_eq!(live.quality(session(1)), None, "nothing heard yet");
    tunnel.hear_client(report(Some(30), 20));
    let heard = live.quality(session(1)).expect("one report");
    assert_eq!(heard.numbers.hub_round_trip_ms, Some(30.0));
    assert_eq!(heard.link, None);
    assert_eq!(
        tunnel.quality_summary().map(|summary| summary.reports),
        Some(1)
    );
    drop(tunnel);
    assert_eq!(
        live.quality(session(1)),
        None,
        "a closed tunnel keeps nothing"
    );
}
