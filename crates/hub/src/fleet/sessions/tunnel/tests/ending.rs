//! K4 Section 5 as amended by R-032, D-9.

use std::{io, time::Duration};

use super::super::ending::{CLIENT_IDLE, Cause, End, Ending, GATEWAY_SILENCE, gateway_written};
use crate::fleet::events::Severity;
use crate::fleet::sessions::{EndReason, Protocol};

#[test]
fn sec_007_server_certificate_mismatch_ends_4003_error_and_endsession_maps_back() {
    let expected = Ending {
        close_code: 4003,
        reason: EndReason::ServerCertificateMismatch,
        severity: Severity::Error,
    };
    assert_eq!(Cause::ServerCertificateMismatch.ending(), expected);
    for reason in EndReason::ALL {
        assert_eq!(Cause::from(reason).ending().reason, reason, "{reason:?}");
    }
}

#[test]
fn k4_relay_timings_are_5_and_15_seconds() {
    assert_eq!(GATEWAY_SILENCE, Duration::from_secs(5));
    assert_eq!(CLIENT_IDLE, Duration::from_secs(15));
}

#[test]
fn k4_5_a_guacd_write_that_fails_or_stalls_is_gateway_error() {
    assert_eq!(gateway_written(Some(&Ok(()))), Ok(()));
    let broken = Err(io::ErrorKind::BrokenPipe.into());
    let failed = gateway_written(Some(&broken)).unwrap_err();
    assert_eq!(failed.cause, Cause::GatewayError);
    assert_eq!(
        failed.message.of(Protocol::Rdp),
        "The connection to the gateway failed, so the hub closed the session."
    );
    let stalled = gateway_written(None).unwrap_err();
    assert_eq!(stalled.cause, Cause::GatewayError);
    assert_eq!(
        stalled.message.of(Protocol::Rdp),
        "The gateway stopped reading what the hub sent, so the hub closed the session."
    );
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
        let refused = Cause::AuthFailed.message().of(protocol);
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
        assert_eq!(cause.decided_by_hub(), by_hub, "{cause:?}");
    }
    for reason in EndReason::ALL {
        let cause = Cause::from(reason);
        assert!(table.iter().any(|(row, _)| *row == cause), "{reason:?}");
    }
}
