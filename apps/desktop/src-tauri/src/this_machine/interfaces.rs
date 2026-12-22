//! The addresses of this computer's network interfaces that are up. The web view compares them
//! with the address of a device before a display session, so that it can say that the device is
//! this computer (TRL-033).

use std::net::IpAddr;

use nix::{
    ifaddrs::{InterfaceAddress, getifaddrs},
    net::if_::InterfaceFlags,
    sys::socket::SockaddrStorage,
};

/// Reads the interfaces of this computer.
pub(super) fn read() -> nix::Result<Vec<IpAddr>> {
    Ok(up_addresses(getifaddrs()?))
}

/// The IP address of each interface that is up, each address once and sorted. An interface that
/// is down gives none; an entry with no IP address (the link layer of an interface) gives none. An
/// IPv6 address has no zone.
pub(super) fn up_addresses(interfaces: impl IntoIterator<Item = InterfaceAddress>) -> Vec<IpAddr> {
    let mut addresses: Vec<IpAddr> = interfaces
        .into_iter()
        .filter(|interface| interface.flags.contains(InterfaceFlags::IFF_UP))
        .filter_map(|interface| interface.address.as_ref().and_then(ip_of))
        .collect();
    addresses.sort_unstable();
    addresses.dedup();
    addresses
}

fn ip_of(address: &SockaddrStorage) -> Option<IpAddr> {
    address
        .as_sockaddr_in()
        .map(|v4| IpAddr::V4(v4.ip()))
        .or_else(|| address.as_sockaddr_in6().map(|v6| IpAddr::V6(v6.ip())))
}
