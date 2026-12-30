//! The quality numbers that the relay hears and never forwards to guacd (RA-067, K4 Section 4).

use super::super::{gateway::gateway_lag, relay::ClientStep};
use super::{decoded, relay};
use crate::fleet::sessions::quality::{ClientReport, GatewayLag};

#[test]
fn ra_067_the_client_report_is_kept_and_not_forwarded() {
    let step = relay().on_client(decoded("0.,7.quality,2.42,2.29,1.1,7.1250000;"));
    let report = ClientReport {
        hub_round_trip_ms: Some(42),
        frames: 29,
        dropped_frames: 1,
        bytes: 1_250_000,
    };
    assert_eq!(step, ClientStep::Report(report));
}

#[test]
fn ra_067_a_second_with_no_ping_answer_reports_an_unknown_round_trip() {
    let step = relay().on_client(decoded("0.,7.quality,0.,1.0,1.0,1.0;"));
    let report = ClientReport {
        hub_round_trip_ms: None,
        frames: 0,
        dropped_frames: 0,
        bytes: 0,
    };
    assert_eq!(step, ClientStep::Report(report));
}

#[test]
fn ra_067_a_report_of_another_form_is_dropped_and_keeps_the_tunnel() {
    for wire in [
        "0.,7.quality;",
        "0.,7.quality,2.42,2.29,1.1;",
        "0.,7.quality,2.42,2.29,1.1,1.0,1.0;",
        "0.,7.quality,3.-42,2.29,1.1,1.0;",
        "0.,7.quality,3.+42,2.29,1.1,1.0;",
        "0.,7.quality,2.42,0.,1.1,1.0;",
        "0.,7.quality,2.42,2.29,1.1,10.1234567890;",
        "0.,7.QUALITY,2.42,2.29,1.1,1.0;",
    ] {
        assert_eq!(relay().on_client(decoded(wire)), ClientStep::Drop, "{wire}");
    }
}

#[test]
fn ra_067_the_gateway_lag_is_read_and_still_forwarded() {
    let wire = "3.lag,2.40,1.5;";
    let lag = GatewayLag {
        round_trip_ms: 40,
        processing_ms: 5,
    };
    assert_eq!(gateway_lag(&decoded(wire)), Some(lag));
    assert_eq!(
        relay().on_gateway(decoded(wire)),
        super::super::relay::GatewayStep::Forward(decoded(wire))
    );
}

#[test]
fn ra_067_a_lag_of_another_form_gives_no_numbers() {
    for wire in [
        "3.lag,2.40;",
        "3.lag,2.40,1.5,1.1;",
        "3.lag,3.4.0,1.5;",
        "3.lag,2.40,10.1234567890;",
        "4.sync,2.40,1.5;",
    ] {
        assert_eq!(gateway_lag(&decoded(wire)), None, "{wire}");
    }
}

#[test]
fn ra_069_a_switch_of_the_preset_passes_and_a_malformed_one_is_dropped() {
    let switch = decoded("6.preset,3.low;");
    assert_eq!(
        relay().on_client(switch.clone()),
        ClientStep::Forward(switch)
    );
    for malformed in ["6.preset,4.fast;", "6.preset;", "6.preset,3.low,3.low;"] {
        assert_eq!(
            relay().on_client(decoded(malformed)),
            ClientStep::Drop,
            "{malformed}"
        );
    }
}

#[test]
fn drs_004_a_client_turns_its_video_off_and_not_on() {
    let off = decoded("5.video,3.off;");
    assert_eq!(relay().on_client(off.clone()), ClientStep::Forward(off));
    for other in [
        "5.video;",
        "5.video,2.on;",
        "5.video,3.off,1.2;",
        "5.video,1.2,1.0,10.video/h264;",
    ] {
        assert_eq!(
            relay().on_client(decoded(other)),
            ClientStep::Drop,
            "{other}"
        );
    }
}
