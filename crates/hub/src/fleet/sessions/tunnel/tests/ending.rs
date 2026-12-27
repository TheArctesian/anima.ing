//! K4 Section 5 as amended by R-032, D-9.

use std::time::Duration;

use session_relay::{CLIENT_IDLE, Cause, Detail, GATEWAY_SILENCE};

use crate::fleet::events::Severity;
use crate::fleet::sessions::{
    EndReason, Protocol,
    end::{End, Ending, decided_by_hub, message},
};

fn row(close_code: u16, reason: EndReason, severity: Severity) -> (u16, Ending) {
    (close_code, Ending { reason, severity })
}

fn ending(cause: Cause) -> (u16, Ending) {
    (cause.close_code(), cause.into())
}

#[test]
fn k4_operator_and_client_close_end_1000_operator_info() {
    let expected = row(1000, EndReason::Operator, Severity::Info);
    assert_eq!(ending(Cause::OperatorClosed), expected);
}

#[test]
fn k4_remote_close_ends_1000_remote_closed_info() {
    let expected = row(1000, EndReason::RemoteClosed, Severity::Info);
    assert_eq!(ending(Cause::RemoteClosed), expected);
}

#[test]
fn k4_gateway_error_ends_1011_warning() {
    let expected = row(1011, EndReason::GatewayError, Severity::Warning);
    assert_eq!(ending(Cause::GatewayError), expected);
}

#[test]
fn k4_auth_failure_ends_1011_warning() {
    let expected = row(1011, EndReason::AuthFailed, Severity::Warning);
    assert_eq!(ending(Cause::AuthFailed), expected);
}

#[test]
fn sec_007_host_key_mismatch_ends_4001_error() {
    let expected = row(4001, EndReason::HostKeyMismatch, Severity::Error);
    assert_eq!(ending(Cause::HostKeyMismatch), expected);
}

#[test]
fn sec_007_server_certificate_mismatch_ends_4003_error_and_endsession_maps_back() {
    let expected = row(4003, EndReason::ServerCertificateMismatch, Severity::Error);
    assert_eq!(ending(Cause::ServerCertificateMismatch), expected);
    for reason in EndReason::ALL {
        assert_eq!(
            Ending::from(Cause::from(reason)).reason,
            reason,
            "{reason:?}"
        );
    }
}

#[test]
fn k4_idle_timeout_ends_4002_timeout_info() {
    let expected = row(4002, EndReason::Timeout, Severity::Info);
    assert_eq!(ending(Cause::Timeout), expected);
}

#[test]
fn k4_hub_shutdown_ends_1001_hub_shutdown_info() {
    let expected = row(1001, EndReason::HubShutdown, Severity::Info);
    assert_eq!(ending(Cause::HubShutdown), expected);
}

#[test]
fn gw_011_an_invalid_instruction_ends_1002_protocol_error_warning() {
    let expected = row(1002, EndReason::ProtocolError, Severity::Warning);
    assert_eq!(ending(Cause::InvalidInstruction), expected);
}

#[test]
fn k4_relay_timings_are_5_and_15_seconds() {
    assert_eq!(GATEWAY_SILENCE, Duration::from_secs(5));
    assert_eq!(CLIENT_IDLE, Duration::from_secs(15));
}

#[test]
fn k4_5_each_detail_of_a_relay_has_the_words_of_the_hub() {
    for (cause, detail, words) in [
        (
            Cause::GatewayError,
            Detail::GatewayLost,
            "The connection to the gateway failed, so the hub closed the session.",
        ),
        (
            Cause::GatewayError,
            Detail::GatewayStoppedReading,
            "The gateway stopped reading what the hub sent, so the hub closed the session.",
        ),
        (
            Cause::Timeout,
            Detail::ClientStoppedReading,
            "The client stopped reading what the hub sent, so the hub closed the RDP session.",
        ),
        (
            Cause::RemoteClosed,
            Detail::Plain,
            "The device or the gateway closed the RDP session.",
        ),
    ] {
        let end = End::relayed(session_relay::End::detailed(cause, detail), None);
        assert_eq!((end.cause, end.by), (cause, None));
        assert_eq!(end.message.of(Protocol::Rdp), words);
    }
}

#[test]
fn ra_008_an_end_message_names_the_session_protocol() {
    for (protocol, name) in [
        (Protocol::Rdp, "RDP"),
        (Protocol::Vnc, "VNC"),
        (Protocol::Ssh, "SSH"),
    ] {
        let end = End::from(Cause::OperatorClosed);
        assert_eq!(
            end.message.of(protocol),
            format!("The operator closed the {name} session.")
        );
        let refused = message(Cause::AuthFailed).of(protocol);
        assert_eq!(refused, format!("The device refused the {name} sign-in."));
    }
}

#[test]
fn log_014_only_the_client_and_the_far_side_end_a_session_as_the_request() {
    let table = [
        (Cause::OperatorClosed, false),
        (Cause::RemoteClosed, false),
        (Cause::AuthFailed, true),
        (Cause::GatewayError, true),
        (Cause::HostKeyMismatch, true),
        (Cause::ServerCertificateMismatch, true),
        (Cause::Timeout, true),
        (Cause::HubShutdown, true),
        (Cause::InvalidInstruction, true),
        (Cause::VncUserNameNotUsed, true),
    ];
    for (cause, by_hub) in table {
        assert_eq!(decided_by_hub(cause), by_hub, "{cause:?}");
    }
    for reason in EndReason::ALL {
        let cause = Cause::from(reason);
        assert!(table.iter().any(|(row, _)| *row == cause), "{reason:?}");
    }
}
