//! What the hub checks before it sends the credential of a session anywhere (K4 Section 2, SEC-007, R-032).

use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};

use session_relay::Desktop;
use sqlx::PgPool;
use tokio::time::timeout;

use super::NotOpened;
use crate::{
    fingerprint::CertificateFingerprint,
    fleet::{
        credentials::Vault,
        devices::{self, Device, RdpSecurity},
        sessions::{
            PendingTicket,
            connection_test::{
                ReadError, Reply, TLS_PROTOCOLS, read_server_certificate, read_vnc_certificate,
            },
            start::{certificate_required, protocol_off},
            tunnel::{
                arguments::{device_port, pinned_security},
                route::Timing,
            },
        },
        ssh::{self, SshError, Target},
        targets::{self, AddressPolicy, TargetError},
        trust::{self, ServerCertificate},
    },
};

/// What the checks read and how long each can take.
#[derive(Clone, Copy)]
pub(in crate::fleet::sessions::tunnel) struct Checks<'a> {
    pub(in crate::fleet::sessions::tunnel) db: &'a PgPool,
    pub(in crate::fleet::sessions::tunnel) vault: &'a Vault,
    pub(in crate::fleet::sessions::tunnel) policy: &'a AddressPolicy,
    pub(in crate::fleet::sessions::tunnel) timing: Timing,
}

/// A device that passed: its record as read now, with the security that its server chose.
pub(in crate::fleet::sessions::tunnel) struct Checked {
    pub(in crate::fleet::sessions::tunnel) desktop: Desktop,
    pub(in crate::fleet::sessions::tunnel) device: Device,
    pub(in crate::fleet::sessions::tunnel) address: SocketAddr,
    pub(super) certificate: Option<ServerCertificate>,
}

pub(in crate::fleet::sessions::tunnel) enum Check {
    Passed(Box<Checked>),
    CertificateChanged,
}

/// Safe to drop at any await: it sends no credential.
pub(in crate::fleet::sessions::tunnel) async fn check(
    checks: Checks<'_>,
    ticket: &PendingTicket,
) -> Result<Check, NotOpened> {
    let Checks {
        db, policy, timing, ..
    } = checks;
    let desktop = ticket.protocol.desktop().ok_or(NotOpened::NotDesktop)?;
    let mut device = devices::get(db, ticket.device)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => NotOpened::DeviceGone,
            other => NotOpened::Devices(other),
        })?;
    if protocol_off(&device, ticket.protocol).is_some() {
        return Err(NotOpened::ProtocolOff);
    }
    let certificate = certificate(db, &device, desktop).await?;
    let port = device_port(desktop, &device);
    let address = if ticket.wake_sent {
        let awake = awake(&device.host, port, policy, timing.reconnect);
        timeout(timing.woken_opening, awake)
            .await
            .map_err(|_| NotOpened::NotAwake)??
    } else {
        timeout(timing.connect, target(&device.host, port, policy))
            .await
            .map_err(|_| NotOpened::Unresolved)??
    };
    let address = SocketAddr::new(address, port);
    let pinned = certificate
        .as_ref()
        .filter(|_| desktop == Desktop::Vnc || certificate_required(&device.rdp));
    if let Some(accepted) = pinned {
        let Some(chosen) = presents(checks, address, accepted, desktop).await? else {
            return Ok(Check::CertificateChanged);
        };
        if let Verified::Rdp(chosen) = chosen {
            device.rdp.security = pinned_security(device.rdp.security, chosen);
        }
    }
    Ok(Check::Passed(Box::new(Checked {
        desktop,
        device,
        address,
        certificate,
    })))
}

/// An RDP session that needs a certificate and has none is refused, as `start` refuses it (K4 Section 2).
async fn certificate(
    db: &PgPool,
    device: &Device,
    desktop: Desktop,
) -> Result<Option<ServerCertificate>, NotOpened> {
    let accepted = match desktop {
        Desktop::Rdp => trust::server_certificates(db, &[device.id]).await,
        Desktop::Vnc => trust::vnc_server_certificates(db, &[device.id]).await,
    }
    .map_err(|error| NotOpened::Sessions(error.into()))?
    .remove(&device.id);
    if desktop == Desktop::Rdp && accepted.is_none() && certificate_required(&device.rdp) {
        return Err(NotOpened::NoCertificate);
    }
    Ok(accepted)
}

enum Verified {
    Rdp(RdpSecurity),
    Vnc,
}

async fn presents(
    checks: Checks<'_>,
    address: SocketAddr,
    accepted: &ServerCertificate,
    desktop: Desktop,
) -> Result<Option<Verified>, NotOpened> {
    if desktop == Desktop::Rdp {
        return rdp_presents(checks, address, accepted)
            .await
            .map(|chosen| chosen.map(Verified::Rdp));
    }
    let host = address.ip().to_string();
    let target = Target {
        host: &host,
        port: address.port(),
        policy: checks.policy,
    };
    let presented = read_vnc_certificate(target, checks.timing.connect)
        .await
        .map_err(unread)?;
    Ok(presented
        .filter(|presented| {
            accepted
                .fingerprint_sha256
                .parse::<CertificateFingerprint>()
                .is_ok_and(|accepted| accepted == presented.fingerprint)
        })
        .map(|_| Verified::Vnc))
}

fn unread(error: ReadError) -> NotOpened {
    match error {
        ReadError::Unresolved => NotOpened::Unresolved,
        ReadError::RefusedTarget => NotOpened::RefusedTarget,
        other => NotOpened::CertificateUnread(other),
    }
}

/// `None` when another certificate is presented; the address is an IP, so it is not resolved again.
async fn rdp_presents(
    checks: Checks<'_>,
    address: SocketAddr,
    accepted: &ServerCertificate,
) -> Result<Option<RdpSecurity>, NotOpened> {
    let host = address.ip().to_string();
    let target = Target {
        host: &host,
        port: address.port(),
        policy: checks.policy,
    };
    let read = read_server_certificate(target, TLS_PROTOCOLS, checks.timing.connect).await;
    match read.map_err(unread)? {
        Reply::Certificate(presented, chosen) => Ok(accepted
            .fingerprint_sha256
            .parse::<CertificateFingerprint>()
            .is_ok_and(|accepted| accepted == presented.fingerprint)
            .then_some(chosen)),
        Reply::Standard => Err(NotOpened::StandardOnly),
        Reply::Refused => Err(NotOpened::SecurityRefused),
    }
}

/// The first resolved address, when `policy` lets the gateway reach every one (R-030, R-032).
async fn target(host: &str, port: u16, policy: &AddressPolicy) -> Result<IpAddr, NotOpened> {
    let checked =
        targets::resolve_checked(host, port, policy)
            .await
            .map_err(|error| match error {
                TargetError::Refused => NotOpened::RefusedTarget,
                TargetError::Unresolved => NotOpened::Unresolved,
            })?;
    checked
        .first()
        .map(SocketAddr::ip)
        .ok_or(NotOpened::Unresolved)
}

/// The probe connection is closed at once; guacd makes its own.
async fn awake(
    host: &str,
    port: u16,
    policy: &AddressPolicy,
    retry: Duration,
) -> Result<IpAddr, NotOpened> {
    let stream = ssh::connect_waking(Target { host, port, policy }, retry)
        .await
        .map_err(|error| match error {
            SshError::RefusedTarget => NotOpened::RefusedTarget,
            _ => NotOpened::Unresolved,
        })?;
    // A computer on the link has no network address to wake; its link answers for it.
    let answered = stream.network_peer().ok_or(NotOpened::NotAwake)?;
    Ok(answered.to_canonical())
}
