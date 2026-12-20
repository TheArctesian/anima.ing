//! One subnet for each network of a managed project, from a range that the program keeps for
//! Anima (contract K10 Section 6.4.4, "The subnet of each network", HOST-069).

mod routes;

pub(crate) use routes::engine_networks;
#[cfg(any(target_os = "linux", test))]
pub(crate) use routes::routes;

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

/// What the program reads of the machine directly before the plan of a start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InUse {
    /// What a new subnet must not overlap: the addresses and the routes of the machine, the
    /// networks of the engine and the subnets that the program recorded for other applications.
    pub blocks: Vec<Block>,
    /// The IPv4 subnets of each network of the engine, by the name of the network.
    pub engine: Vec<(String, Vec<Block>)>,
}

/// Why a network of the project has no subnet of the range, or keeps one that overlaps; the
/// program writes `subnet=` with the word of the note to its log (K10 Section 6.4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// The network exists with a subnet that is not recorded: it keeps the subnet of the engine,
    /// so that Compose never makes it again (`engine`).
    Engine,
    /// The recorded subnet overlaps an address, a route or a network of the machine. A network
    /// that exists keeps it; one that does not gets a new subnet or none (`overlap`).
    Overlap,
    /// The range has no free subnet: the engine chooses one (`none`).
    None,
}

impl Note {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Engine => "engine",
            Self::Overlap => "overlap",
            Self::None => "none",
        }
    }
}

/// The subnets that the final form gives, and the notes of the networks of the project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Given {
    pub subnets: Vec<Subnet>,
    pub notes: Vec<(String, Note)>,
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

/// The subnet of each of `networks` of `project` (K10 Section 6.4.4). A network that the engine
/// has keeps the subnet that it has (`existing`), since a changed `ipam` makes Compose 2.31
/// and later stop the project and make the network again, and earlier versions keep the network
/// as it is. A network that the engine does not have gets its recorded subnet when
/// that overlaps nothing, else the first subnet of [`RANGE`] that overlaps nothing of `in_use`,
/// of the other entries of `recorded` and of the subnets given before it, else none.
pub(crate) fn given(
    (project, networks): (&str, &[String]),
    recorded: &[Subnet],
    in_use: &InUse,
) -> Given {
    let mut given = Given::default();
    for network in networks {
        let kept = recorded
            .iter()
            .find(|one| &one.network == network)
            .map(|one| one.block);
        let name = format!("{project}_{network}");
        let existing = in_use.engine.iter().find(|(one, _)| *one == name);
        let (block, notes) = if let Some((_, subnets)) = existing {
            self::existing(kept, subnets, &in_use.blocks)
        } else {
            let used = |candidate: Block| {
                let others = recorded.iter().filter(|one| &one.network != network);
                in_use
                    .blocks
                    .iter()
                    .chain(others.map(|one| &one.block))
                    .chain(given.subnets.iter().map(|one| &one.block))
                    .any(|block| block.overlaps(candidate))
            };
            made(kept, used)
        };
        given
            .notes
            .extend(notes.iter().map(|note| (network.clone(), *note)));
        given.subnets.extend(block.map(|block| Subnet {
            network: network.clone(),
            block,
        }));
    }
    given
}

/// A network that the engine has: its recorded subnet when the engine has it, else its one IPv4
/// subnet when that is a subnet of [`RANGE`], which only the program gives (the record is gone or
/// old), else none.
fn existing(
    kept: Option<Block>,
    subnets: &[Block],
    blocks: &[Block],
) -> (Option<Block>, Vec<Note>) {
    let own = match (kept.filter(|block| subnets.contains(block)), subnets) {
        (Some(block), _) => Some(block),
        (None, [one]) if one.is_of_the_range() => Some(*one),
        (None, _) => None,
    };
    match own {
        // Its own bridge and route are the same block; any other overlap is noted.
        Some(block) => {
            let near = blocks
                .iter()
                .any(|one| one.overlaps(block) && *one != block);
            (
                Some(block),
                near.then_some(Note::Overlap).into_iter().collect(),
            )
        }
        None => (None, vec![Note::Engine]),
    }
}

/// A network that Compose makes: its recorded subnet when it is free, else a free one, else none.
fn made(kept: Option<Block>, used: impl Fn(Block) -> bool) -> (Option<Block>, Vec<Note>) {
    let mut notes = Vec::new();
    if let Some(block) = kept {
        if !used(block) {
            return (Some(block), notes);
        }
        notes.push(Note::Overlap);
    }
    let block = free(used);
    if block.is_none() {
        notes.push(Note::None);
    }
    (block, notes)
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

/// The record to write: the subnets of the version that starts, then each entry of `recorded` for
/// a network that this version does not have, at most [`MAX_RECORDED`] entries. A network of this
/// version with no subnet loses its entry: the engine does not have that subnet.
pub(crate) fn record(given: &[Subnet], networks: &[String], recorded: &[Subnet]) -> Vec<Subnet> {
    let others = recorded
        .iter()
        .filter(|old| !networks.contains(&old.network));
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
