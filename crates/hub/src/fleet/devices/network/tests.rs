//! RA-075, TRL-004.

use super::{InterfaceKind, NetworkInterface, reported_mac, share_network};

const CARD: [u8; 6] = [0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc];

fn interface(kind: InterfaceKind, networks: &[&str], default_route: bool) -> NetworkInterface {
    NetworkInterface {
        kind,
        mac: Some(CARD),
        ipv4: networks.iter().map(|text| text.parse().unwrap()).collect(),
        default_route,
    }
}

#[test]
fn ra_075_the_hub_takes_the_mac_address_of_the_wired_interface_with_the_default_route() {
    let found = [
        interface(InterfaceKind::Wired, &["10.0.0.5/24"], false),
        NetworkInterface {
            mac: Some([0x3c, 0, 0, 0, 0, 1]),
            ..interface(InterfaceKind::Wired, &["192.168.1.20/24"], true)
        },
    ];
    let taken = reported_mac(&found).unwrap();
    assert_eq!(taken.octets(), [0x3c, 0, 0, 0, 0, 1]);
}

#[test]
fn ra_075_no_mac_address_qualifies_without_a_wired_interface_on_the_default_route() {
    for kind in [InterfaceKind::Wireless, InterfaceKind::Virtual] {
        assert_eq!(
            reported_mac(&[interface(kind, &["10.0.0.5/24"], true)]),
            None
        );
    }
    assert_eq!(
        reported_mac(&[interface(InterfaceKind::Wired, &["10.0.0.5/24"], false)]),
        None
    );
    let no_mac = NetworkInterface {
        mac: None,
        ..interface(InterfaceKind::Wired, &["10.0.0.5/24"], true)
    };
    assert_eq!(reported_mac(&[no_mac]), None);
    assert_eq!(reported_mac(&[]), None);
}

#[test]
fn trl_004_two_devices_share_a_network_only_on_a_local_network_of_a_card() {
    let target = [interface(InterfaceKind::Wired, &["192.168.1.20/24"], true)];
    let neighbour = [interface(
        InterfaceKind::Wireless,
        &["192.168.1.77/24"],
        true,
    )];
    assert!(share_network(&neighbour, &target));
    let other_lan = [interface(InterfaceKind::Wired, &["192.168.2.77/24"], true)];
    assert!(!share_network(&other_lan, &target));
    let over_docker = [interface(
        InterfaceKind::Virtual,
        &["192.168.1.77/24"],
        false,
    )];
    assert!(!share_network(&over_docker, &target), "a virtual interface");
    let tailnet = [interface(InterfaceKind::Wired, &["100.64.1.2/10"], false)];
    let tailnet_target = [interface(InterfaceKind::Wired, &["100.64.1.9/10"], false)];
    assert!(!share_network(&tailnet, &tailnet_target), "100.64.0.0/10");
    let link_local = [interface(InterfaceKind::Wired, &["169.254.3.4/16"], false)];
    let link_local_target = [interface(InterfaceKind::Wired, &["169.254.9.9/16"], false)];
    assert!(
        !share_network(&link_local, &link_local_target),
        "link-local"
    );
    assert!(!share_network(&neighbour, &[]), "a target with no report");
}
