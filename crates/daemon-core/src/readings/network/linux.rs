//! The interfaces of a Linux computer (RA-075): the files of `/sys/class/net`, the default
//! route of `/proc/net/route` and the IPv4 addresses that `ip -4 -o addr show` lists.

use super::{InterfaceKind, Ipv4Network, NetworkInterface, hardware_address, reported};
use crate::readings::lines;

pub const SYS_CLASS_NET: &str = "/sys/class/net";

pub const ROUTES: &str = "/proc/net/route";

/// `ip -4 -o addr show`: one line for each IPv4 address. The relay of a site reads the same.
pub const IP_ARGS: [&str; 4] = ["-4", "-o", "addr", "show"];

/// `ARPHRD_ETHER`, which Wi-Fi cards also give.
const ETHERNET: u16 = 1;

/// `ARPHRD_LOOPBACK`.
const LOOPBACK: u16 = 772;

/// What the files of `/sys/class/net/<name>` say about one interface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    /// The file `type`.
    pub hardware_type: Option<u16>,
    /// The file `address`, as written.
    pub address: Option<String>,
    /// The folder `wireless` or the link `phy80211` is there.
    pub wireless: bool,
    /// The folder `bridge` is there.
    pub bridge: bool,
    /// The link `device` is there: the interface has a card on a bus.
    pub device: bool,
}

/// The kind of `card`; `None` for loopback, which is not reported.
#[must_use]
pub fn kind(card: &Card) -> Option<InterfaceKind> {
    match card.hardware_type {
        Some(LOOPBACK) => None,
        _ if card.wireless => Some(InterfaceKind::Wireless),
        Some(ETHERNET) if card.device && !card.bridge => Some(InterfaceKind::Wired),
        _ => Some(InterfaceKind::Virtual),
    }
}

/// The name and the address of each line of `ip -4 -o addr show`. A name `eth0@if23` is `eth0`.
#[must_use]
pub fn addresses(output: &[u8]) -> Vec<(String, Ipv4Network)> {
    lines(output)
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let _index = words.next()?;
            let name = words.next()?.split('@').next()?;
            if words.next()? != "inet" {
                return None;
            }
            let network = words.next()?.parse::<Ipv4Network>().ok()?;
            Some((name.to_owned(), network))
        })
        .collect()
}

/// The interfaces of the default route with the lowest metric, from `/proc/net/route`.
#[must_use]
pub fn default_routes(output: &[u8]) -> Vec<String> {
    let routes: Vec<(&str, u32)> = lines(output)
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<&str> = line.split_whitespace().collect();
            let up = u16::from_str_radix(columns.get(3)?, 16).ok()? & 1 == 1;
            let default = *columns.get(1)? == "00000000" && *columns.get(7)? == "00000000";
            let metric = columns.get(6)?.parse::<u32>().ok()?;
            (up && default).then_some((*columns.first()?, metric))
        })
        .collect();
    let Some(lowest) = routes.iter().map(|(_, metric)| *metric).min() else {
        return Vec::new();
    };
    routes
        .into_iter()
        .filter(|(_, metric)| *metric == lowest)
        .map(|(name, _)| name.to_owned())
        .collect()
}

/// The report of a Linux computer: each card that is not loopback, with its addresses and its
/// share of the default route. An output that could not be read gives no addresses or routes.
#[must_use]
pub fn interfaces(
    cards: &[Card],
    ip_output: Option<&[u8]>,
    routes: Option<&[u8]>,
) -> Vec<NetworkInterface> {
    let addresses = ip_output.map_or_else(Vec::new, addresses);
    let defaults = routes.map_or_else(Vec::new, default_routes);
    let found = cards
        .iter()
        .filter_map(|card| {
            let kind = kind(card)?;
            let mac = (card.hardware_type == Some(ETHERNET))
                .then(|| card.address.as_deref().and_then(hardware_address))
                .flatten();
            let ipv4 = addresses
                .iter()
                .filter(|(name, _)| *name == card.name)
                .map(|(_, network)| *network)
                .collect();
            let default_route = defaults.contains(&card.name);
            Some(NetworkInterface {
                kind,
                mac,
                ipv4,
                default_route,
            })
        })
        .collect();
    reported(found)
}
