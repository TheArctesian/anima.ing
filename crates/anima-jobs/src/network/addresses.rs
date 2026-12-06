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

/// The widest network of an interface that the rule denies: an IPv4 `/8` and an IPv6 `/16`. A
/// wider mask is not a network of a LAN, and the rule then denies the address alone.
const WIDEST: (u32, u32) = (8, 16);

/// The network of a public address with the prefix of its interface, as an entry of the rule
/// (`203.0.113.0/24`); `None` for a whole address or a prefix wider than [`WIDEST`].
#[must_use]
pub fn network(address: IpAddr, prefix: u32) -> Option<String> {
    let (widest, bits) = match address {
        IpAddr::V4(_) => (WIDEST.0, 32),
        IpAddr::V6(_) => (WIDEST.1, 128),
    };
    if !is_public(address) || prefix < widest || prefix >= bits {
        return None;
    }
    let first = match address {
        IpAddr::V4(v4) => IpAddr::V4(Ipv4Addr::from_bits(
            v4.to_bits() >> (32 - prefix) << (32 - prefix),
        )),
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from_bits(
            v6.to_bits() >> (128 - prefix) << (128 - prefix),
        )),
    };
    Some(format!("{first}/{prefix}"))
}

/// Each public address of each interface of the computer, in order and once. An error of the
/// system gives none; the probe of the router and of the ranges still runs.
#[must_use]
pub fn of_computer() -> Vec<IpAddr> {
    let mut found: Vec<IpAddr> = interfaces()
        .into_iter()
        .map(|(address, _)| address)
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// The network of each public address of each interface of the computer, so that the rule denies
/// the other computers of a public LAN too.
#[must_use]
pub fn networks_of_computer() -> Vec<String> {
    let mut found: Vec<String> = interfaces()
        .into_iter()
        .filter_map(|(address, prefix)| network(address, prefix))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Each public address of each interface, with the prefix of its mask.
fn interfaces() -> Vec<(IpAddr, u32)> {
    let Ok(interfaces) = nix::ifaddrs::getifaddrs() else {
        return Vec::new();
    };
    interfaces
        .filter_map(|interface| {
            let (address, mask) = (interface.address?, interface.netmask?);
            let v4 = address.as_sockaddr_in().zip(mask.as_sockaddr_in());
            let v6 = address.as_sockaddr_in6().zip(mask.as_sockaddr_in6());
            v4.map(|(at, mask)| (IpAddr::V4(at.ip()), mask.ip().to_bits().count_ones()))
                .or_else(|| {
                    v6.map(|(at, mask)| (IpAddr::V6(at.ip()), mask.ip().to_bits().count_ones()))
                })
        })
        .filter(|(address, _)| is_public(*address))
        .collect()
}
