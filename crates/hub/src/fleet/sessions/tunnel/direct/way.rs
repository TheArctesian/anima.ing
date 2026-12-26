//! Which sessions can go directly between two devices (K4 Section 15.1). Pure.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{
    io::ErrorKind,
    net::{IpAddr, Ipv6Addr},
};

use async_graphql::Enum;

use crate::fleet::{
    devices::Device,
    sessions::{PendingTicket, Protocol},
    targets::on_link,
};

/// K1 `SessionHubReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "SessionHubReason")]
pub(in crate::fleet::sessions) enum HubReason {
    ClientNotOnLink,
    DeviceNotOnLink,
    SameDevice,
    /// The session needs what the gateway of the shown device lacks: sound, the microphone, the shared drive, or
    /// a device that was just woken.
    Settings,
    /// A rule limits the session. The hub applies it until the shown device may (OD-DRS3).
    Restricted,
    NotSupported,
    NotAnswered,
}

/// The two devices of a direct session, by their addresses on the link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ends {
    pub(super) client: Ipv6Addr,
    pub(super) shown: Ipv6Addr,
}

/// # Errors
/// Why the session goes through the hub.
pub(super) fn ends(ticket: &PendingTicket, device: &Device) -> Result<Ends, HubReason> {
    let client = link_address(ticket.client.0).ok_or(HubReason::ClientNotOnLink)?;
    let shown = device
        .host
        .parse()
        .ok()
        .and_then(link_address)
        .ok_or(HubReason::DeviceNotOnLink)?;
    if client == shown {
        return Err(HubReason::SameDevice);
    }
    let more = match ticket.protocol {
        Protocol::Ssh => return Err(HubReason::NotSupported),
        Protocol::Vnc => false,
        Protocol::Rdp => device.rdp.audio_out || device.rdp.microphone || device.rdp.shared_drive,
    };
    if more || ticket.wake_sent {
        return Err(HubReason::Settings);
    }
    if ticket.view_only || !device.transfer.copy || !device.transfer.paste {
        return Err(HubReason::Restricted);
    }
    Ok(Ends { client, shown })
}

fn link_address(address: IpAddr) -> Option<Ipv6Addr> {
    match address {
        IpAddr::V6(address) if on_link(IpAddr::V6(address)) => Some(address),
        _ => None,
    }
}

/// The reason for a refused dial of [`crate::fleet::targets::direct_session`].
pub(super) const fn refused(dial: ErrorKind) -> HubReason {
    match dial {
        ErrorKind::PermissionDenied | ErrorKind::InvalidData => HubReason::NotSupported,
        _ => HubReason::NotAnswered,
    }
}
