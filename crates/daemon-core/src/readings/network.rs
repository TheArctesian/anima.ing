//! The network interfaces of a computer, for Wake-on-LAN (RA-075, TRL-004): the kind, the MAC
//! address, the IPv4 networks and the default route of each. A MAC address is personal data of
//! the network: no reader here logs one (LOG-007).

pub mod linux;
pub mod macos;
#[cfg(test)]
mod tests;

use std::{fmt, net::Ipv4Addr, str::FromStr};

/// The most interfaces one report holds (K8 Section 4).
pub const MAX_INTERFACES: usize = 32;

/// The most IPv4 addresses of one interface in a report (K8 Section 4).
pub const MAX_ADDRESSES: usize = 8;

/// The most broadcast addresses a wake relay sends to, each with its own `wakeonlan` (RA-075).
pub const MAX_BROADCASTS: usize = 8;

/// Docker's own interfaces on a relay: never the network of a device that sleeps.
const DOCKER_NAMES: [&str; 3] = ["docker", "br-", "veth"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterfaceKind {
    /// A physical Ethernet card.
    Wired,
    Wireless,
    /// A bridge, a tunnel, a VPN, a container network or anything else with no card of its own.
    Virtual,
}

/// An address and the length of its prefix, as `192.168.1.20/24`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ipv4Network {
    address: Ipv4Addr,
    prefix: u8,
}

impl Ipv4Network {
    #[must_use]
    pub const fn new(address: Ipv4Addr, prefix: u8) -> Option<Self> {
        if prefix > 32 {
            return None;
        }
        Some(Self { address, prefix })
    }

    /// From a netmask such as `255.255.255.0`; `None` for a mask with a gap.
    #[must_use]
    pub fn masked(address: Ipv4Addr, mask: u32) -> Option<Self> {
        let prefix = u8::try_from(mask.leading_ones()).ok()?;
        (mask.count_ones() == mask.leading_ones()).then_some(Self { address, prefix })
    }

    #[must_use]
    pub const fn address(self) -> Ipv4Addr {
        self.address
    }

    #[must_use]
    pub const fn prefix(self) -> u8 {
        self.prefix
    }

    fn mask(self) -> u32 {
        u32::MAX
            .checked_shl(32 - u32::from(self.prefix))
            .unwrap_or(0)
    }

    /// The first address of the network.
    #[must_use]
    pub fn network(self) -> Ipv4Addr {
        Ipv4Addr::from(u32::from(self.address) & self.mask())
    }

    /// The broadcast address; `None` for a prefix of 31 or 32, which has none.
    #[must_use]
    pub fn broadcast(self) -> Option<Ipv4Addr> {
        (self.prefix <= 30).then(|| Ipv4Addr::from(u32::from(self.address) | !self.mask()))
    }

    /// Both are on the same IPv4 network: the same prefix and the same first address.
    #[must_use]
    pub fn shares(self, other: Self) -> bool {
        self.prefix == other.prefix && self.network() == other.network()
    }

    /// A network that a Wake-on-LAN packet may go to (TRL-004): it has a broadcast address and
    /// is not loopback, link-local, the shared space of VPNs (100.64.0.0/10) or the benchmark
    /// space (198.18.0.0/15).
    #[must_use]
    pub fn is_local_network(self) -> bool {
        let [first, second, ..] = self.address.octets();
        let shared = first == 100 && second & 0xc0 == 64;
        let benchmark = first == 198 && second & 0xfe == 18;
        self.broadcast().is_some()
            && !self.address.is_loopback()
            && !self.address.is_link_local()
            && !self.address.is_unspecified()
            && !shared
            && !benchmark
    }
}

impl FromStr for Ipv4Network {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (address, prefix) = text.split_once('/').ok_or(())?;
        let prefix = prefix
            .parse::<u8>()
            .ok()
            .filter(|_| !prefix.starts_with('+'));
        Self::new(address.parse().map_err(|_| ())?, prefix.ok_or(())?).ok_or(())
    }
}

impl fmt::Display for Ipv4Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.address, self.prefix)
    }
}

/// One interface of a report (K8 Section 4). `Debug` hides the MAC address (LOG-007).
#[derive(Clone, PartialEq, Eq)]
pub struct NetworkInterface {
    pub kind: InterfaceKind,
    /// `None` when the interface has none, and for a randomized (locally administered) address,
    /// which a sleeping card does not answer to (RA-075).
    pub mac: Option<[u8; 6]>,
    pub ipv4: Vec<Ipv4Network>,
    /// The interface carries the route that the computer uses by default.
    pub default_route: bool,
}

impl fmt::Debug for NetworkInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkInterface")
            .field("kind", &self.kind)
            .field("mac", &self.mac.map(|_| ".."))
            .field("ipv4", &self.ipv4)
            .field("default_route", &self.default_route)
            .finish()
    }
}

/// Six pairs of hexadecimal digits joined by `:`, in either case; `None` for the zero address, a
/// group address and a locally administered one, which is randomized (RA-075).
#[must_use]
pub fn hardware_address(text: &str) -> Option<[u8; 6]> {
    let mut octets = [0_u8; 6];
    let mut pairs = text.split(':');
    for octet in &mut octets {
        let pair = pairs.next()?;
        if pair.len() != 2 || !pair.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        *octet = u8::from_str_radix(pair, 16).ok()?;
    }
    let one_card = octets != [0; 6] && octets[0].trailing_zeros() >= 2;
    (pairs.next().is_none() && one_card).then_some(octets)
}

/// The MAC address as a report writes it: lower-case pairs joined by `:`.
#[must_use]
pub fn hardware_text(octets: [u8; 6]) -> String {
    let pairs: Vec<String> = octets.iter().map(|octet| format!("{octet:02x}")).collect();
    pairs.join(":")
}

/// The interfaces worth a report: each with a MAC address or an IPv4 address, at most
/// [`MAX_INTERFACES`], the wired and wireless ones first, each with at most [`MAX_ADDRESSES`].
#[must_use]
pub fn reported(found: Vec<NetworkInterface>) -> Vec<NetworkInterface> {
    let mut kept: Vec<NetworkInterface> = found
        .into_iter()
        .filter(|interface| interface.mac.is_some() || !interface.ipv4.is_empty())
        .map(|mut interface| {
            interface.ipv4.truncate(MAX_ADDRESSES);
            interface
        })
        .collect();
    kept.sort_by_key(|interface| interface.kind == InterfaceKind::Virtual);
    kept.truncate(MAX_INTERFACES);
    kept
}

/// Where a wake relay sends its packets (RA-075): the broadcast address of each local network of
/// its interfaces, once each, at most [`MAX_BROADCASTS`], Docker's own interfaces left out.
#[must_use]
pub fn relay_broadcasts(found: impl IntoIterator<Item = (String, Ipv4Network)>) -> Vec<Ipv4Addr> {
    let mut broadcasts = Vec::new();
    for (name, network) in found {
        let docker = DOCKER_NAMES.iter().any(|prefix| name.starts_with(prefix));
        if docker || !network.is_local_network() {
            continue;
        }
        if let Some(broadcast) = network.broadcast()
            && !broadcasts.contains(&broadcast)
            && broadcasts.len() < MAX_BROADCASTS
        {
            broadcasts.push(broadcast);
        }
    }
    broadcasts
}
