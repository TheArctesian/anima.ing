//! The interfaces of a Mac (RA-075): `ifconfig`, `route -n get default` and
//! `networksetup -listallhardwareports`. The relay of a site that is a Mac reads `ifconfig` too.

use std::net::Ipv4Addr;

use super::{InterfaceKind, Ipv4Network, NetworkInterface, hardware_address, reported};
use crate::readings::lines;

pub const ROUTE_ARGS: [&str; 3] = ["-n", "get", "default"];

pub const NETWORKSETUP_ARGS: [&str; 1] = ["-listallhardwareports"];

/// The names of the hardware port of a Wi-Fi card, the second one before macOS 10.7.
const WIRELESS_PORTS: [&str; 2] = ["Wi-Fi", "AirPort"];

/// One interface of `ifconfig`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub mac: Option<[u8; 6]>,
    pub ipv4: Vec<Ipv4Network>,
}

/// Each interface of `ifconfig`: a line `en0: flags=…` and its indented lines `ether …` and
/// `inet <address> netmask 0x<mask> …`.
#[must_use]
pub fn listed(output: &[u8]) -> Vec<Listed> {
    let mut found: Vec<Listed> = Vec::new();
    for line in lines(output) {
        if !line.starts_with(char::is_whitespace) {
            if let Some((name, _)) = line.split_once(": flags=") {
                found.push(Listed {
                    name: name.to_owned(),
                    mac: None,
                    ipv4: Vec::new(),
                });
            }
            continue;
        }
        let Some(current) = found.last_mut() else {
            continue;
        };
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["ether", mac, ..] => current.mac = hardware_address(mac),
            ["inet", address, "netmask", mask, ..]
            | ["inet", address, "-->", _, "netmask", mask, ..] => {
                current.ipv4.extend(inet(address, mask));
            }
            _ => {}
        }
    }
    found
}

/// The name and the address of each IPv4 address of `ifconfig`, as `linux::addresses` gives them.
#[must_use]
pub fn addresses(output: &[u8]) -> Vec<(String, Ipv4Network)> {
    listed(output)
        .into_iter()
        .flat_map(|interface| {
            let name = interface.name;
            interface
                .ipv4
                .into_iter()
                .map(move |network| (name.clone(), network))
        })
        .collect()
}

fn inet(address: &str, mask: &str) -> Option<Ipv4Network> {
    let address = address.parse::<Ipv4Addr>().ok()?;
    let mask = u32::from_str_radix(mask.strip_prefix("0x")?, 16).ok()?;
    Ipv4Network::masked(address, mask)
}

/// The device name of each hardware port, with the port: `("Wi-Fi", "en0")`.
#[must_use]
pub fn hardware_ports(output: &[u8]) -> Vec<(String, String)> {
    let mut ports = Vec::new();
    let mut port = None;
    for line in lines(output) {
        if let Some(name) = line.strip_prefix("Hardware Port: ") {
            port = Some(name.trim().to_owned());
        } else if let (Some(device), Some(name)) = (line.strip_prefix("Device: "), port.take()) {
            ports.push((name, device.trim().to_owned()));
        }
    }
    ports
}

/// The interface of the default route, from `route -n get default`.
#[must_use]
pub fn default_interface(output: &[u8]) -> Option<String> {
    lines(output).find_map(|line| {
        let name = line.trim().strip_prefix("interface:")?.trim();
        (!name.is_empty()).then(|| name.to_owned())
    })
}

/// A port of Wi-Fi is wireless; a bridge (Thunderbolt Bridge) and an interface that is no
/// hardware port (`utun`, `awdl`, `llw`) are virtual; each other port is wired.
fn kind(name: &str, ports: &[(String, String)]) -> InterfaceKind {
    let port = ports.iter().find(|(_, device)| device == name);
    match port {
        Some((port, _)) if WIRELESS_PORTS.contains(&port.as_str()) => InterfaceKind::Wireless,
        Some(_) if !name.starts_with("bridge") => InterfaceKind::Wired,
        _ => InterfaceKind::Virtual,
    }
}

/// The report of a Mac: each interface of `ifconfig` but loopback. Without the hardware ports
/// each interface is virtual, so the hub takes no MAC address from it.
#[must_use]
pub fn interfaces(
    ifconfig: &[u8],
    ports: Option<&[u8]>,
    route: Option<&[u8]>,
) -> Vec<NetworkInterface> {
    let ports = ports.map_or_else(Vec::new, hardware_ports);
    let default = route.and_then(default_interface);
    let found = listed(ifconfig)
        .into_iter()
        .filter(|interface| !interface.name.starts_with("lo"))
        .map(|interface| NetworkInterface {
            kind: kind(&interface.name, &ports),
            mac: interface.mac,
            ipv4: interface.ipv4,
            default_route: default.as_deref() == Some(interface.name.as_str()),
        })
        .collect();
    reported(found)
}
