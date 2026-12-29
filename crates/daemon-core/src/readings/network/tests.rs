//! RA-075, TRL-004: the report of the interfaces on Linux and macOS, and the broadcast
//! addresses of a wake relay.

mod linux;
mod macos;

use std::net::Ipv4Addr;

use super::{InterfaceKind, Ipv4Network, MAX_INTERFACES, NetworkInterface};

/// The network of `text`, as `a.b.c.d/p`.
fn net(text: &str) -> Ipv4Network {
    text.parse().unwrap()
}

#[test]
fn ra_075_a_report_holds_at_most_32_interfaces_and_the_cards_first() {
    let virtual_one = NetworkInterface {
        kind: InterfaceKind::Virtual,
        mac: None,
        ipv4: vec![net("10.9.0.1/24"); 12],
        default_route: false,
    };
    let wired = NetworkInterface {
        kind: InterfaceKind::Wired,
        ..virtual_one.clone()
    };
    let mut found = vec![virtual_one; 40];
    found.push(wired);
    let kept = super::reported(found);
    assert_eq!(kept.len(), MAX_INTERFACES);
    assert_eq!(kept[0].kind, InterfaceKind::Wired);
    assert!(kept.iter().all(|interface| interface.ipv4.len() == 8));
}

#[test]
fn trl_004_a_network_is_shared_by_prefix_and_first_address() {
    assert!(net("192.168.1.20/24").shares(net("192.168.1.99/24")));
    assert!(!net("192.168.1.20/24").shares(net("192.168.1.99/25")));
    assert!(!net("192.168.1.20/24").shares(net("192.168.2.20/24")));
    assert_eq!(
        net("192.168.1.20/24").network(),
        Ipv4Addr::new(192, 168, 1, 0)
    );
    assert_eq!(net("10.1.2.3/31").broadcast(), None);
    assert_eq!(net("10.1.2.3/0").network(), Ipv4Addr::UNSPECIFIED);
    assert!("10.1.2.3/33".parse::<Ipv4Network>().is_err());
    assert!("10.1.2.3".parse::<Ipv4Network>().is_err());
    assert_eq!(net("10.1.2.3/8").to_string(), "10.1.2.3/8");
}

#[test]
fn trl_004_tunnels_vpns_link_local_and_the_benchmark_space_are_no_local_network() {
    for refused in [
        "127.0.0.1/8",
        "169.254.10.1/16",
        "100.64.1.1/10",
        "100.127.0.1/16",
        "198.18.0.1/15",
        "198.19.255.1/24",
        "10.0.0.1/32",
    ] {
        assert!(!net(refused).is_local_network(), "{refused}");
    }
    for local in [
        "192.168.1.20/24",
        "10.0.0.7/16",
        "100.128.0.1/16",
        "198.20.0.1/24",
    ] {
        assert!(net(local).is_local_network(), "{local}");
    }
}
