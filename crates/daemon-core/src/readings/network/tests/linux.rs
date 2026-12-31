//! RA-075: the cards of `/sys/class/net`, the output of `ip -4 -o addr show` and the routes of
//! `/proc/net/route` on Linux.

use std::net::Ipv4Addr;

use super::net;
use crate::readings::network::{
    InterfaceKind, MAX_BROADCASTS, NetworkInterface, hardware_address, hardware_text, linux,
    relay_broadcasts,
};

const IP: &str = "\
1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever preferred_lft forever
2: enp3s0    inet 192.168.1.20/24 brd 192.168.1.255 scope global dynamic enp3s0\\       valid_lft 86000sec preferred_lft 86000sec
3: wlp2s0    inet 10.0.0.7/16 brd 10.0.255.255 scope global wlp2s0\\       valid_lft forever preferred_lft forever
4: docker0    inet 172.17.0.1/16 brd 172.17.255.255 scope global docker0\\       valid_lft forever preferred_lft forever
5: tailscale0    inet 100.101.102.103/32 scope global tailscale0\\       valid_lft forever preferred_lft forever
6: eth9@if23    inet 192.168.7.2/24 brd 192.168.7.255 scope global eth9\\       valid_lft forever preferred_lft forever
";

const ROUTES: &str = "\
Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT
wlp2s0\t00000000\t0100000A\t0003\t0\t0\t600\t00000000\t0\t0\t0
enp3s0\t00000000\t0101A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0
enp3s0\t0001A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0
";

fn card(name: &str, address: &str) -> linux::Card {
    linux::Card {
        name: name.to_owned(),
        hardware_type: Some(1),
        address: Some(address.to_owned()),
        device: true,
        ..linux::Card::default()
    }
}

fn linux_cards() -> Vec<linux::Card> {
    vec![
        linux::Card {
            hardware_type: Some(772),
            ..card("lo", "00:00:00:00:00:00")
        },
        card("enp3s0", "3c:22:fb:aa:bb:cc"),
        linux::Card {
            wireless: true,
            ..card("wlp2s0", "8a:22:fb:aa:bb:cd")
        },
        linux::Card {
            bridge: true,
            device: false,
            ..card("docker0", "02:42:ac:11:00:01")
        },
        linux::Card {
            hardware_type: Some(65534),
            address: None,
            device: false,
            ..card("tailscale0", "")
        },
    ]
}

#[test]
fn ra_075_linux_reports_each_card_with_its_kind_mac_networks_and_default_route() {
    let found = linux::interfaces(&linux_cards(), Some(IP.as_bytes()), Some(ROUTES.as_bytes()));
    let wired = NetworkInterface {
        kind: InterfaceKind::Wired,
        mac: Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]),
        ipv4: vec![net("192.168.1.20/24")],
        default_route: true,
    };
    let wireless = NetworkInterface {
        kind: InterfaceKind::Wireless,
        mac: None,
        ipv4: vec![net("10.0.0.7/16")],
        default_route: false,
    };
    let docker = NetworkInterface {
        kind: InterfaceKind::Virtual,
        mac: None,
        ipv4: vec![net("172.17.0.1/16")],
        default_route: false,
    };
    let vpn = NetworkInterface {
        ipv4: vec![net("100.101.102.103/32")],
        ..docker.clone()
    };
    assert_eq!(found, [wired, wireless, docker, vpn]);
}

#[test]
fn ra_075_a_randomized_mac_address_is_left_out() {
    assert_eq!(
        hardware_address("8a:22:fb:aa:bb:cd"),
        None,
        "locally administered"
    );
    assert_eq!(
        hardware_address("01:00:5e:00:00:01"),
        None,
        "a group address"
    );
    assert_eq!(hardware_address("00:00:00:00:00:00"), None);
    assert_eq!(hardware_address("3c:22:fb:aa:bb"), None);
    assert_eq!(hardware_address("3c:22:fb:aa:bb:cc:dd"), None);
    assert_eq!(
        hardware_address("3C:22:FB:AA:BB:CC"),
        Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc])
    );
    assert_eq!(
        hardware_text([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]),
        "3c:22:fb:aa:bb:cc"
    );
}

#[test]
fn ra_075_the_default_route_with_the_lowest_metric_wins() {
    assert_eq!(linux::default_routes(ROUTES.as_bytes()), ["enp3s0"]);
    assert_eq!(
        linux::default_routes(b"Iface\tDestination\n"),
        Vec::<String>::new()
    );
}

#[test]
fn ra_075_a_card_with_no_bus_device_or_with_a_bridge_is_virtual() {
    let bridge = linux::Card {
        bridge: true,
        ..card("vmbr0", "3c:22:fb:aa:bb:cc")
    };
    assert_eq!(linux::kind(&bridge), Some(InterfaceKind::Virtual));
    let veth = linux::Card {
        device: false,
        ..card("veth1", "3c:22:fb:aa:bb:cc")
    };
    assert_eq!(linux::kind(&veth), Some(InterfaceKind::Virtual));
}

#[test]
fn ra_075_with_no_address_output_linux_still_reports_the_mac_addresses() {
    let found = linux::interfaces(&linux_cards(), None, None);
    assert_eq!(
        found.len(),
        1,
        "only the wired card has a usable MAC address"
    );
    assert_eq!(found[0].mac, Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]));
    assert!(!found[0].default_route);
}

#[test]
fn ra_075_a_relay_sends_to_each_local_broadcast_address_once() {
    let mut found = linux::addresses(IP.as_bytes());
    found.push(("enp4s0".to_owned(), net("192.168.1.30/24")));
    found.push(("br-1a2b".to_owned(), net("172.18.0.1/16")));
    let broadcasts = relay_broadcasts(found);
    assert_eq!(
        broadcasts,
        [
            Ipv4Addr::new(192, 168, 1, 255),
            Ipv4Addr::new(10, 0, 255, 255),
            Ipv4Addr::new(192, 168, 7, 255),
        ]
    );
    let many = (0..20).map(|third| (format!("eth{third}"), net(&format!("10.{third}.0.1/24"))));
    assert_eq!(relay_broadcasts(many).len(), MAX_BROADCASTS);
}

#[test]
fn log_007_the_debug_form_of_an_interface_holds_no_mac_address() {
    let found = linux::interfaces(&linux_cards(), Some(IP.as_bytes()), None);
    let text = format!("{found:?}");
    assert!(!text.contains("3c"), "{text}");
    assert!(!text.contains("60"), "{text}");
}
