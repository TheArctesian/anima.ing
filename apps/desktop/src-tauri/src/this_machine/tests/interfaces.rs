//! Made-up interfaces stand in for this computer's own; no test reads its real interfaces.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddrV4, SocketAddrV6};

use nix::{ifaddrs::InterfaceAddress, net::if_::InterfaceFlags, sys::socket::SockaddrStorage};

use super::super::interfaces::up_addresses;

const LAN: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 20);
const VPN: Ipv4Addr = Ipv4Addr::new(100, 64, 0, 7);
const LINK_LOCAL: Ipv6Addr = Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0x20);

fn interface(name: &str, up: bool, address: Option<IpAddr>) -> InterfaceAddress {
    let flags = if up {
        InterfaceFlags::IFF_UP | InterfaceFlags::IFF_RUNNING
    } else {
        InterfaceFlags::empty()
    };
    let address = address.map(|ip| match ip {
        IpAddr::V4(v4) => SockaddrStorage::from(SocketAddrV4::new(v4, 0)),
        IpAddr::V6(v6) => SockaddrStorage::from(SocketAddrV6::new(v6, 0, 0, 3)),
    });
    InterfaceAddress {
        interface_name: name.to_owned(),
        flags,
        address,
        netmask: None,
        broadcast: None,
        destination: None,
    }
}

#[test]
fn each_address_of_an_interface_that_is_up_is_given_once() {
    let addresses = up_addresses([
        interface("lo", true, Some(Ipv4Addr::LOCALHOST.into())),
        interface("en0", true, None),
        interface("en0", true, Some(LAN.into())),
        interface("en0", true, Some(LINK_LOCAL.into())),
        interface("tailscale0", true, Some(VPN.into())),
        interface("bridge0", true, Some(LAN.into())),
    ]);
    assert_eq!(
        addresses,
        [
            IpAddr::from(VPN),
            Ipv4Addr::LOCALHOST.into(),
            LAN.into(),
            LINK_LOCAL.into()
        ]
    );
}

#[test]
fn an_interface_that_is_down_gives_no_address() {
    let addresses = up_addresses([
        interface("en1", false, Some(LAN.into())),
        interface("utun3", false, Some(VPN.into())),
    ]);
    assert_eq!(addresses, Vec::<IpAddr>::new());
}
