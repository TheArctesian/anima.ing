//! One subnet for each network of a managed project, from a range that the program keeps for
//! Anima (contract K10 Section 6.4.4, "The subnet of each network", HOST-069).

use std::{fmt, net::Ipv4Addr};

use compose_rules::Node;
use serde::Deserialize;

use crate::json::{self, Json};

/// An IPv4 network: its first address and the length of its prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Block {
    first: u32,
    prefix: u8,
}

/// The range that the program keeps for the networks of the applications that Anima installed.
pub const RANGE: Block = Block {
    first: u32::from_be_bytes([10, 231, 0, 0]),
    prefix: 16,
};

/// The prefix of one subnet: 64 addresses, 61 for containers after the gateway.
pub const PREFIX: u8 = 26;

/// The most entries of the record of one application.
pub const MAX_RECORDED: usize = 32;

const MAX_RECORD_BYTES: usize = 8 * 1024;

const fn mask(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    }
}

impl Block {
    /// The network of `address` with `prefix`; `None` for a prefix above 32.
    #[must_use]
    pub fn of(address: Ipv4Addr, prefix: u8) -> Option<Self> {
        (prefix <= 32).then(|| Self {
            first: u32::from(address) & mask(prefix),
            prefix,
        })
    }

    /// The network of `a.b.c.d/n`; the bits of the host are dropped. `None` for any other text,
    /// also an IPv6 network.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = text.split_once('/')?;
        if prefix.is_empty() || prefix.len() > 2 || !prefix.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Self::of(address.parse().ok()?, prefix.parse().ok()?)
    }

    #[must_use]
    pub const fn prefix(self) -> u8 {
        self.prefix
    }

    const fn last(self) -> u32 {
        self.first | !mask(self.prefix)
    }

    #[must_use]
    pub const fn overlaps(self, other: Self) -> bool {
        self.first <= other.last() && other.first <= self.last()
    }

    /// A subnet that the program gives: one of [`PREFIX`] inside [`RANGE`].
    #[must_use]
    pub const fn is_of_the_range(self) -> bool {
        self.prefix == PREFIX && RANGE.overlaps(self)
    }
}

impl fmt::Display for Block {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", Ipv4Addr::from(self.first), self.prefix)
    }
}

/// The subnet of one network of an application, as the program records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subnet {
    pub network: String,
    pub block: Block,
}

/// The networks of a project that Compose makes: each top-level network, and `default` when a
/// service has no `networks` or names `default`.
pub(crate) fn networks_of(document: &Node) -> Vec<String> {
    let mut names: Vec<String> = document
        .get("networks")
        .and_then(Node::entries)
        .unwrap_or(&[])
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    let services = document.get("services").and_then(Node::entries);
    let joins_default =
        services
            .unwrap_or(&[])
            .iter()
            .any(|(_, service)| match service.get("networks") {
                None | Some(Node::Null) => true,
                Some(Node::List(items)) => {
                    items.is_empty() || items.iter().any(|item| item.text() == Some("default"))
                }
                Some(Node::Map(entries)) => {
                    entries.is_empty() || entries.iter().any(|(name, _)| name == "default")
                }
                Some(Node::Text(_)) => false,
            });
    if joins_default && !names.iter().any(|name| name == "default") {
        names.push("default".to_owned());
    }
    names
}

/// Each of `networks` with its subnet in `recorded`, else with the first subnet of [`RANGE`] that
/// overlaps nothing of `in_use`, of `recorded` and of the subnets given before it. A network for
/// which no subnet is free gets no entry.
pub(crate) fn given(networks: &[String], recorded: &[Subnet], in_use: &[Block]) -> Vec<Subnet> {
    let mut given: Vec<Subnet> = Vec::new();
    for network in networks {
        let kept = recorded
            .iter()
            .find(|one| &one.network == network)
            .map(|one| one.block);
        let used = |candidate: Block| {
            in_use
                .iter()
                .chain(recorded.iter().map(|one| &one.block))
                .chain(given.iter().map(|one| &one.block))
                .any(|block| block.overlaps(candidate))
        };
        if let Some(block) = kept.or_else(|| free(used)) {
            given.push(Subnet {
                network: network.clone(),
                block,
            });
        }
    }
    given
}

fn free(used: impl Fn(Block) -> bool) -> Option<Block> {
    let size = 1_u32 << (32 - PREFIX);
    let count = 1_u32 << (PREFIX - RANGE.prefix);
    (0..count)
        .map(|index| Block {
            first: RANGE.first + index * size,
            prefix: PREFIX,
        })
        .find(|candidate| !used(*candidate))
}

/// The record to write: the subnets of the version that starts, then each other entry of
/// `recorded`, at most [`MAX_RECORDED`] entries.
pub(crate) fn record(given: &[Subnet], recorded: &[Subnet]) -> Vec<Subnet> {
    let others = recorded
        .iter()
        .filter(|old| !given.iter().any(|new| new.network == old.network));
    given
        .iter()
        .chain(others)
        .take(MAX_RECORDED)
        .cloned()
        .collect()
}

/// The record as the program writes it in `files/subnets.json`.
pub(crate) fn written(record: &[Subnet]) -> Vec<u8> {
    let one = |subnet: &Subnet| {
        Json::Record(vec![
            ("network".to_owned(), Json::text(&subnet.network)),
            ("subnet".to_owned(), Json::Text(subnet.block.to_string())),
        ])
    };
    json::written(&Json::List(record.iter().map(one).collect())).into_bytes()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    network: String,
    subnet: String,
}

/// The record that [`written`] wrote; `None` for anything else: a name that is not a name, a
/// subnet that the program does not give, a network or a subnet that is there two times.
pub(crate) fn recorded(bytes: &[u8]) -> Option<Vec<Subnet>> {
    if bytes.len() > MAX_RECORD_BYTES {
        return None;
    }
    let entries: Vec<Entry> = serde_json::from_slice(bytes).ok()?;
    if entries.len() > MAX_RECORDED {
        return None;
    }
    let mut record: Vec<Subnet> = Vec::with_capacity(entries.len());
    for entry in entries {
        let block = Block::parse(&entry.subnet)
            .filter(|block| block.is_of_the_range() && block.to_string() == entry.subnet)?;
        let twice = record
            .iter()
            .any(|one| one.network == entry.network || one.block == block);
        if twice || !compose_rules::forms::is_name(&entry.network) {
            return None;
        }
        record.push(Subnet {
            network: entry.network,
            block,
        });
    }
    Some(record)
}

/// The networks of the routes of `/proc/net/route` (Linux), other than the default route. Each
/// address is the hexadecimal of the bytes of the network in the order of the machine.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn routes(table: &str) -> Vec<Block> {
    let field = |text: &str| {
        u32::from_str_radix(text, 16)
            .ok()
            .map(|value| Ipv4Addr::from(value.to_ne_bytes()))
    };
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<&str> = line.split_whitespace().collect();
            let destination = field(columns.get(1)?)?;
            let mask = u32::from(field(columns.get(7)?)?);
            let prefix = u8::try_from(mask.count_ones()).ok()?;
            (prefix > 0 && mask == self::mask(prefix))
                .then(|| Block::of(destination, prefix))
                .flatten()
        })
        .collect()
}
