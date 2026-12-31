//! RA-075: the output of `ifconfig`, `networksetup -listallhardwareports` and
//! `route -n get default` on macOS.

use std::net::Ipv4Addr;

use super::net;
use crate::readings::network::{InterfaceKind, NetworkInterface, macos, relay_broadcasts};

const IFCONFIG: &str = "\
lo0: flags=8049<UP,LOOPBACK,RUNNING,MULTICAST> mtu 16384
\tinet 127.0.0.1 netmask 0xff000000
en0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\toptions=6460<TSO4,TSO6,CHANNEL_IO,PARTIAL_CSUM,ZEROINVERT_CSUM>
\tether 3c:22:fb:aa:bb:cc
\tinet6 fe80::1c2b:aaaa:bbbb:cccc%en0 prefixlen 64 secured scopeid 0xb
\tinet 192.168.1.23 netmask 0xffffff00 broadcast 192.168.1.255
\tstatus: active
en1: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tether 52:aa:bb:cc:dd:ee
\tinet 10.0.0.9 netmask 0xffff0000 broadcast 10.0.255.255
bridge0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tether 36:aa:bb:cc:dd:00
utun3: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1280
\tinet 100.88.1.2 --> 100.88.1.2 netmask 0xffffffff
";

const PORTS: &str = "
Hardware Port: Ethernet
Device: en0
Ethernet Address: 3c:22:fb:aa:bb:cc

Hardware Port: Wi-Fi
Device: en1
Ethernet Address: a4:83:e7:11:22:33

Hardware Port: Thunderbolt Bridge
Device: bridge0
Ethernet Address: 36:aa:bb:cc:dd:00

VLAN Configurations
===================
";

const ROUTE: &str = "   route to: default
destination: default
       mask: default
    gateway: 192.168.1.1
  interface: en0
      flags: <UP,GATEWAY,DONE,STATIC,PRCLONING,GLOBAL>
";

#[test]
fn ra_075_macos_reports_each_interface_with_its_port_kind_and_default_route() {
    let found = macos::interfaces(
        IFCONFIG.as_bytes(),
        Some(PORTS.as_bytes()),
        Some(ROUTE.as_bytes()),
    );
    let wired = NetworkInterface {
        kind: InterfaceKind::Wired,
        mac: Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]),
        ipv4: vec![net("192.168.1.23/24")],
        default_route: true,
    };
    let wireless = NetworkInterface {
        kind: InterfaceKind::Wireless,
        mac: None,
        ipv4: vec![net("10.0.0.9/16")],
        default_route: false,
    };
    let tunnel = NetworkInterface {
        kind: InterfaceKind::Virtual,
        mac: None,
        ipv4: vec![net("100.88.1.2/32")],
        default_route: false,
    };
    assert_eq!(
        found,
        [wired, wireless, tunnel],
        "the bridge has nothing usable"
    );
}

#[test]
fn ra_075_a_mac_without_its_hardware_ports_reports_only_virtual_interfaces() {
    let found = macos::interfaces(IFCONFIG.as_bytes(), None, None);
    assert!(
        found
            .iter()
            .all(|interface| interface.kind == InterfaceKind::Virtual)
    );
}

#[test]
fn ra_075_a_relay_that_is_a_mac_sends_to_the_broadcast_of_its_ifconfig() {
    assert_eq!(
        relay_broadcasts(macos::addresses(IFCONFIG.as_bytes())),
        [
            Ipv4Addr::new(192, 168, 1, 255),
            Ipv4Addr::new(10, 0, 255, 255)
        ]
    );
}
