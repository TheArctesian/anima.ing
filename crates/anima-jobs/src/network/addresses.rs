//! The addresses of the computer that the fixed ranges of the rule do not hold: each public address
//! of each interface (R-NEW-jobspublic).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The shared range of carrier networks and of the VPN, which the unit denies.
const SHARED: (Ipv4Addr, u32) = (Ipv4Addr::new(100, 64, 0, 0), 10);

/// Whether an address is outside each fixed range of the unit, so that the rule needs it as an
/// entry of its own: not loopback, private, link-local, shared, unique local, multicast or empty.
#[must_use]
pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or_else(|| public_v6(v6), public_v4),
    }
}

fn public_v4(address: Ipv4Addr) -> bool {
    let (shared, bits) = SHARED;
    let in_shared = address.to_bits() >> (32 - bits) == shared.to_bits() >> (32 - bits);
    !(address.is_unspecified()
        || address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_multicast()
        || address.is_broadcast()
        || in_shared)
}

fn public_v6(address: Ipv6Addr) -> bool {
    !(address.is_unspecified()
        || address.is_loopback()
        || address.is_multicast()
        || address.is_unicast_link_local()
        || address.is_unique_local())
}

/// Each public address of each interface of the computer, in order and once. An error of the
/// system gives none; the probe of the router and of the ranges still runs.
#[must_use]
pub fn of_computer() -> Vec<IpAddr> {
    let Ok(interfaces) = nix::ifaddrs::getifaddrs() else {
        return Vec::new();
    };
    let mut found: Vec<IpAddr> = interfaces
        .filter_map(|interface| {
            let address = interface.address?;
            address
                .as_sockaddr_in()
                .map(|v4| IpAddr::V4(v4.ip()))
                .or_else(|| address.as_sockaddr_in6().map(|v6| IpAddr::V6(v6.ip())))
        })
        .filter(|address| is_public(*address))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}
