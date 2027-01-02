//! Public unicast address classification for outbound certificate requests and ingress guidance.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Whether `ip` is a public unicast address: not in a private, shared (`100.64.0.0/10`, also the
/// VPN), loopback, link-local, documentation, benchmark, multicast or reserved range.
#[must_use]
pub fn public_unicast(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => public_v6(v6),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let reserved = a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (18..20).contains(&b));
    !(reserved
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_documentation()
        || ip.is_broadcast())
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    let unique_local = first & 0xfe00 == 0xfc00;
    let link_local = first & 0xffc0 == 0xfe80;
    // An address of 6to4 holds an IPv4 address, which can be private.
    let six_to_four = first == 0x2002;
    let documentation = first == 0x2001 && ip.segments()[1] == 0x0db8;
    let global_unicast = first & 0xe000 == 0x2000;
    global_unicast && !(unique_local || link_local || six_to_four || documentation)
}
