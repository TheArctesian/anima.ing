//! The tunnel's opening before the WebSocket upgrade (R-032, K4 Sections 1 to 3).
//! The hub reads the RDP certificate itself before guacd and the password, as guacd reports a mismatch only generically (SEC-007).
//! With `ANY`, guacd gets the TLS security the server chose, so it cannot fall back to standard RDP security.
//! The read is not kept: only a connection test lets the operator accept a certificate.

use std::net::{IpAddr, SocketAddr};

use guac_protocol::ConnectParams;
use session_relay::{Cause, Connected, Desktop, Policy};
use tokio::net::TcpStream;

mod checks;
mod not_opened;

pub(super) use checks::{Check, Checked, Checks, check};
pub(super) use not_opened::NotOpened;

use super::{
    arguments::{Sources, audio, connect_values, time_zone},
    guacd,
    policy::policy_of,
    route::Route,
};
use crate::fleet::{
    credentials::{self, Secret},
    devices::Device,
    sessions::{AskedPicture, PendingTicket, end::End},
    targets::LinkPort,
};

/// What a client that asks for video decodes (K4 Section 3).
const VIDEO: [&str; 1] = ["video/h264"];

pub(super) enum Opening {
    Gateway(Box<Opened>),
    CertificateChanged,
}

/// The policy is read with the device record, so it holds for the session's life (K4 Section 4).
pub(super) struct Opened {
    pub(super) connected: Connected<TcpStream>,
    pub(super) policy: Policy,
    /// Carries guacd to a computer on the link for the session's life (HMD-048).
    pub(super) carried: Option<LinkPort>,
    /// The device's address on the link when `carried` is set, for the path of RA-067.
    pub(super) link_address: Option<IpAddr>,
}

/// Safe to drop at any await: the password leaves the hub only in `connect`, after guacd's `args` (SEC-002).
pub(super) async fn open(route: &Route, ticket: &PendingTicket) -> Result<Opening, NotOpened> {
    let checks = route.checks();
    let checked = match check(checks, ticket).await? {
        Check::Passed(checked) => checked,
        Check::CertificateChanged => return Ok(Opening::CertificateChanged),
    };
    // guacd cannot reach a computer on the link, so it gets a hub port that carries there (HMD-048).
    let carried = LinkPort::open(checks.policy, checked.address)
        .await
        .map_err(|_| NotOpened::Unreachable)?;
    let place = Place {
        target: carried.as_ref().map_or(checked.address, LinkPort::local),
        drive_root: &route.drive_root,
    };
    let (policy, params) = connecting(checks, ticket, &checked, place).await?;
    let connected = guacd::connect(&route.guacd, checked.desktop, params, route.timing).await?;
    let link_address = carried.as_ref().map(|_| checked.address.ip());
    Ok(Opening::Gateway(Box::new(Opened {
        connected,
        policy,
        carried,
        link_address,
    })))
}

/// The end of a session that did not open, with the operator's message.
pub(super) fn not_opened(ticket: &PendingTicket, error: &NotOpened) -> End {
    tracing::warn!(session = %ticket.session, %error, "the tunnel did not open");
    End::explained(Cause::GatewayError, error.message(ticket.protocol))
}

/// Where the gateway of a session finds the display and the shared drive.
pub(super) struct Place<'a> {
    pub(super) target: SocketAddr,
    pub(super) drive_root: &'a str,
}

/// The rules of the session, and what its gateway gets, with the credential (K4 Section 3).
pub(super) async fn connecting(
    checks: Checks<'_>,
    ticket: &PendingTicket,
    checked: &Checked,
    place: Place<'_>,
) -> Result<(Policy, ConnectParams), NotOpened> {
    let Checked {
        desktop,
        device,
        certificate,
        ..
    } = checked;
    let mut policy = policy_of(*desktop, device, ticket.view_only);
    if ticket.picture == AskedPicture::DeviceStream {
        policy = policy.passing_through().ok_or(NotOpened::NotPassed)?;
    }
    let password = password(checks, device, *desktop).await?;
    let sources = Sources {
        device,
        target: place.target.ip(),
        port: place.target.port(),
        password: password.as_ref(),
        certificate: certificate.as_ref(),
        drive_root: place.drive_root,
    };
    let values = connect_values(policy, &sources)?;
    drop(password);
    let params = ConnectParams {
        display: ticket.display,
        timezone: time_zone(ticket.timezone.as_deref()),
        name: ticket.operator.name.clone(),
        audio: audio(*desktop, device),
        video: if ticket.picture == AskedPicture::Video {
            &VIDEO
        } else {
            &[]
        },
        values,
    };
    Ok((policy, params))
}

/// Opened only for the host the opening resolved; one entered for another host ends the opening (SEC-011).
async fn password(
    checks: Checks<'_>,
    device: &Device,
    desktop: Desktop,
) -> Result<Option<Secret>, NotOpened> {
    let bound = (device.id, device.host.as_str());
    credentials::load_password(checks.db, checks.vault, bound, desktop.into())
        .await
        .map_err(|error| match error {
            credentials::Error::EnteredForOtherHost => NotOpened::CredentialMoved,
            other => NotOpened::Credentials(other),
        })
}
