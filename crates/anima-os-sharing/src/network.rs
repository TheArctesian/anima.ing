//! The networks that this server is on, and the one that is home.
//!
//! A network is home when the router on it has the hardware address that the router had when a
//! person chose the network. An address such as 192.168.1.1 or the name of a Wi-Fi says nothing:
//! many networks have the same one.
#[cfg(test)]
mod tests;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Home {
    pub interface: String,
    /// The hardware address of the router.
    pub router: String,
}

/// A real network card with a private address and a router. Each change of the network changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub place: Place,
    pub hardware: Hardware,
    pub router: Ipv4Addr,
    /// Another card can take the name of one that was pulled out.
    number: u32,
}

/// What the gate and Samba need to know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub interface: String,
    pub address: Ipv4Addr,
    /// The private networks that are directly at the card.
    pub networks: Vec<Net>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hardware {
    pub wifi: bool,
    /// How often the link went up or down. A cable in another socket changes it, also when the
    /// address stays.
    pub changes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Net {
    pub base: IpAddr,
    pub prefix: u8,
}

#[derive(Deserialize)]
struct Interface {
    #[serde(default)]
    ifindex: u32,
    #[serde(default)]
    ifname: String,
    #[serde(default)]
    operstate: String,
    #[serde(default)]
    addr_info: Vec<Address>,
}

#[derive(Deserialize)]
struct Address {
    local: Option<IpAddr>,
    prefixlen: Option<u8>,
}

#[derive(Deserialize)]
struct Way {
    gateway: Option<Ipv4Addr>,
    dev: Option<String>,
    #[serde(default)]
    metric: u32,
}

impl Net {
    const PRIVATE: [Self; 4] = [
        Self::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)), 8),
        Self::new(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 0)), 12),
        Self::new(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 0)), 16),
        Self::new(IpAddr::V6(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0)), 7),
    ];

    pub const fn new(base: IpAddr, prefix: u8) -> Self {
        Self { base, prefix }
    }

    fn of(address: IpAddr, prefix: u8) -> Option<Self> {
        let base = match address {
            IpAddr::V4(address) if prefix <= 32 => {
                let mask = u32::MAX.checked_shl(32 - u32::from(prefix)).unwrap_or(0);
                Ipv4Addr::from(u32::from(address) & mask).into()
            }
            IpAddr::V6(address) if prefix <= 128 => {
                let mask = u128::MAX.checked_shl(128 - u32::from(prefix)).unwrap_or(0);
                Ipv6Addr::from(u128::from(address) & mask).into()
            }
            _ => return None,
        };
        Some(Self::new(base, prefix))
    }

    pub fn holds(self, address: IpAddr) -> bool {
        address.is_ipv4() == self.base.is_ipv4() && Self::of(address, self.prefix) == Some(self)
    }

    /// The whole network is private, not only the address in it.
    fn is_private(self) -> bool {
        let private = Self::PRIVATE.iter();
        private
            .into_iter()
            .any(|class| self.prefix >= class.prefix && class.holds(self.base))
    }
}

/// The links in the answers of `ip -json address show` and `ip -json -4 route show default`.
/// `hardware` knows only real cards, so a bridge, a container, a tunnel and a virtual machine of
/// this server can never be home.
pub fn links(
    addresses: &[u8],
    ways: &[u8],
    hardware: impl Fn(&str) -> Option<Hardware>,
) -> Result<Vec<Link>> {
    let unread = |_| Error::Command("ip");
    let interfaces: Vec<Interface> = serde_json::from_slice(addresses).map_err(unread)?;
    let mut ways: Vec<Way> = serde_json::from_slice(ways).map_err(unread)?;
    ways.sort_by_key(|way| way.metric);
    let links = interfaces.into_iter().filter_map(|interface| {
        let is_up = ["UP", "UNKNOWN"].contains(&interface.operstate.as_str());
        if !is_plain(&interface.ifname) || !is_up {
            return None;
        }
        let hardware = hardware(&interface.ifname)?;
        let mut ways = ways.iter();
        let way = ways.find(|way| way.dev.as_deref() == Some(&interface.ifname))?;
        Some(Link {
            place: interface.place(way.gateway?.into())?,
            hardware,
            router: way.gateway?,
            number: interface.ifindex,
        })
    });
    Ok(links.collect())
}

impl Interface {
    /// The place at this card, when `router` is in a private network that the card is in too.
    fn place(&self, router: IpAddr) -> Option<Place> {
        let own: Vec<_> = self.addr_info.iter().filter_map(private).collect();
        let near = own.iter().find(|(_, net)| net.holds(router));
        let Some((IpAddr::V4(address), _)) = near else {
            return None;
        };
        let mut networks: Vec<_> = own.iter().map(|(_, net)| *net).collect();
        networks.sort_unstable();
        networks.dedup();
        Some(Place {
            interface: self.ifname.clone(),
            address: *address,
            networks,
        })
    }
}

fn private(address: &Address) -> Option<(IpAddr, Net)> {
    let own = address.local?;
    let net = Net::of(own, address.prefixlen?)?;
    net.is_private().then_some((own, net))
}

/// The name goes into the rules of the gate, the configuration of Samba and a command. The kernel
/// allows quotes and many other signs in it.
fn is_plain(interface: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    (1..=15).contains(&interface.len())
        && interface.bytes().all(plain)
        && interface.as_bytes()[0].is_ascii_alphanumeric()
}

/// The hardware address in an answer such as `Unicast reply from 192.168.1.1 [52:54:00:12:34:56]`.
pub fn hardware_address(answer: &str) -> Option<String> {
    let mut words = answer.split(['[', ']', ' ', '\n']);
    let address = words.find(|word| {
        let mut parts = word.split(':');
        let is_byte = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_hexdigit());
        parts.clone().count() == 6 && parts.all(is_byte)
    })?;
    Some(address.to_ascii_lowercase())
}
