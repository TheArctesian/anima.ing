//! The security that each server offers, and what the built gateway does with it (RA-076): it
//! refuses each method it does not have, a certificate that is not the pinned one and the
//! security that a session must not use, with the status that the hub reads. The set-ups that a
//! device has as installed are recorded, not asserted.

use std::time::Duration;

use guac_protocol::ArgValues;

use super::gateway::{Gateway, values_for};
use super::inside;
use super::servers::{self, Server};
use super::{is_up, number, record, text};

const VIEW: (u32, u32) = (1280, 800);
const WRONG_PIN: &str = "sha256:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF";

/// Statuses of `error` (`session.rs`, `handshake.rs`).
const NOT_SERVED: &str = "256";
const UPSTREAM_ERROR: &str = "515";
const UNAUTHORIZED: &str = "769";
const FORBIDDEN: &str = "771";

/// What came of one session.
#[derive(Debug)]
struct Outcome {
    /// The status of the `error` that ended it, if one did.
    status: Option<String>,
    /// Why the worker says the session ended.
    reason: String,
    /// Whether a frame came.
    drew: bool,
    /// Whether the gateway asked for a credential.
    asked: bool,
}

/// A session with `server` with the values of `connect` that `change` made.
async fn attempt(server: &Server, case: &str, change: impl FnOnce(&mut ArgValues)) -> Outcome {
    let mut gateway = Gateway::start().await;
    let mut values = values_for(server, inside::address(server).await).await;
    change(&mut values);
    let outcome = match gateway.open_with(server, values, VIEW).await {
        Err(error) => Outcome {
            status: error.args.get(1).cloned(),
            reason: String::new(),
            drew: false,
            asked: false,
        },
        Ok(mut hub) => {
            let done = |hub: &super::hub::Hub| {
                hub.end.is_some() || hub.closed || hub.asked || !hub.frames.is_empty()
            };
            hub.until(Duration::from_secs(25), done).await;
            Outcome {
                status: hub.end.as_ref().and_then(|end| end.args.get(1).cloned()),
                reason: String::new(),
                drew: !hub.frames.is_empty(),
                asked: hub.asked,
            }
        }
    };
    let outcome = Outcome {
        reason: gateway.ended().await,
        ..outcome
    };
    let fields = [
        text("server", server.name),
        text("case", case),
        text("status", outcome.status.as_deref().unwrap_or("none")),
        text("reason", &outcome.reason),
        number("drew", outcome.drew),
        number("asked", outcome.asked),
    ];
    record("security", &fields);
    outcome
}

/// The gateway refuses the session with the status, for the reason (none: any reason).
async fn refused(
    server: &Server,
    case: &str,
    change: impl FnOnce(&mut ArgValues),
    (status, reason): (&str, &str),
) {
    if !is_up() {
        return;
    }
    let outcome = attempt(server, case, change).await;
    assert_eq!(
        outcome.status.as_deref(),
        Some(status),
        "{}, {case}: {outcome:?}",
        server.name
    );
    if !reason.is_empty() {
        assert_eq!(outcome.reason, reason, "{}, {case}", server.name);
    }
    assert!(!outcome.drew, "{}, {case}: no frame", server.name);
}

const NO_METHOD: &str = "the device offers no sign-in method the gateway has";
const NOT_FINISHED: &str = "the sign-in did not finish";

#[tokio::test]
async fn rsa_aes_is_a_method_the_gateway_does_not_have() {
    for server in [
        servers::TIGERVNC_RSA_AES,
        servers::TIGERVNC_RSA_AES_256,
        servers::TIGERVNC_RSA_AES_SIGN_IN_ONLY,
    ] {
        refused(&server, "as served", |_| {}, (UPSTREAM_ERROR, NO_METHOD)).await;
    }
}

#[tokio::test]
async fn tls_with_a_vnc_password_is_refused_with_and_without_a_pin() {
    let server = servers::TIGERVNC_TLS_PASSWORD;
    let no_pin = |values: &mut ArgValues| values.set("cert-fingerprints", "");
    refused(&server, "no pin", no_pin, (UPSTREAM_ERROR, NO_METHOD)).await;
    refused(&server, "the pin", |_| {}, (UPSTREAM_ERROR, NOT_FINISHED)).await;
}

#[tokio::test]
async fn tls_with_a_user_name_needs_the_pinned_certificate() {
    let server = servers::TIGERVNC_TLS_PLAIN;
    let no_pin = |values: &mut ArgValues| values.set("cert-fingerprints", "");
    refused(&server, "no pin", no_pin, (UPSTREAM_ERROR, NO_METHOD)).await;
    let wrong = |values: &mut ArgValues| values.set("cert-fingerprints", WRONG_PIN);
    refused(
        &server,
        "another pin",
        wrong,
        (UPSTREAM_ERROR, NOT_FINISHED),
    )
    .await;
    let password = |values: &mut ArgValues| values.set("password", "not-the-password");
    let not_signed_in = "the device refused the sign-in";
    refused(
        &server,
        "a wrong password",
        password,
        (UNAUTHORIZED, not_signed_in),
    )
    .await;
}

#[tokio::test]
async fn a_vnc_password_is_refused_when_wrong_and_a_user_name_is_not_used() {
    let server = servers::TIGERVNC_PASSWORD;
    let password = |values: &mut ArgValues| values.set("password", "not-the-password");
    let not_signed_in = "the device refused the sign-in";
    refused(
        &server,
        "a wrong password",
        password,
        (UNAUTHORIZED, not_signed_in),
    )
    .await;
    let user = |values: &mut ArgValues| values.set("username", "demo");
    let not_used = "the device offers no sign-in method that uses a user name";
    refused(&server, "a user name", user, (FORBIDDEN, not_used)).await;
}

#[tokio::test]
async fn a_server_with_no_sign_in_is_refused_while_the_session_has_a_password() {
    let server = servers::TIGERVNC_NONE;
    let password = |values: &mut ArgValues| values.set("password", "secret12");
    refused(&server, "a password", password, (UPSTREAM_ERROR, NO_METHOD)).await;
    if !is_up() {
        return;
    }
    let outcome = attempt(&server, "no password", |_| {}).await;
    assert!(
        outcome.drew,
        "{}: draws with no sign-in: {outcome:?}",
        server.name
    );
}

#[tokio::test]
async fn rdp_refuses_security_that_xrdp_does_not_offer_or_must_not_be_used() {
    let server = servers::XRDP;
    let nla = |values: &mut ArgValues| values.set("security", "nla");
    let not_offered = "the device does not offer the security the session must use";
    refused(&server, "NLA", nla, (UPSTREAM_ERROR, not_offered)).await;
    let wrong = |values: &mut ArgValues| values.set("cert-fingerprints", WRONG_PIN);
    let other = "the device's certificate is not the accepted one";
    refused(&server, "another pin", wrong, (UPSTREAM_ERROR, other)).await;
    // Standard RDP security is refused in the handshake, before the device is reached.
    let standard = |values: &mut ArgValues| values.set("security", "rdp");
    refused(&server, "standard RDP security", standard, (NOT_SERVED, "")).await;
}

/// Records what the gateway does with a set-up as a device has it; asserts only that the session
/// ended or drew in time.
async fn as_served(server: &Server, case: &str, change: impl FnOnce(&mut ArgValues)) {
    if !is_up() {
        return;
    }
    let outcome = attempt(server, case, change).await;
    let ended = outcome.status.is_some() || outcome.drew || outcome.asked;
    assert!(
        ended,
        "{}, {case}: an end or a frame in time: {outcome:?}",
        server.name
    );
}

#[tokio::test]
async fn set_ups_as_installed_are_recorded() {
    as_served(&servers::TIGERVNC_AS_INSTALLED, "a VNC password", |_| {}).await;
    as_served(&servers::X11VNC_TLS, "the pin and a VNC password", |_| {}).await;
    as_served(
        &servers::WAYVNC_AS_ON_A_PI,
        "the pin and a user name",
        |_| {},
    )
    .await;
    let password = |values: &mut ArgValues| values.set("password", "not-the-password");
    as_served(&servers::XRDP, "a wrong password over TLS", password).await;
}
