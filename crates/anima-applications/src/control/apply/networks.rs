//! What a new subnet of a project must not overlap (contract K10 Section 6.4.4, HOST-069): the
//! addresses and the routes of the machine, the networks of the engine and the subnets of the
//! other applications. Read directly before the plan of a start, with the subnets of each
//! network of the engine by its name.
use std::{fs, time::Instant};

use crate::{
    Paths,
    execution::{Fault, check_socket, files::Store, process},
    final_form::subnets::{Block, InUse, Note},
    forms::{is_lower_hex, is_uuid},
};

use super::records;

/// The most networks of the engine that the program reads.
const MAX_NETWORKS: usize = 1024;

/// The most bytes of `/proc/net/fib_trie` that the program reads: a machine with more routes is
/// a router, and the routes after the limit are not seen.
#[cfg(target_os = "linux")]
const MAX_TRIE_BYTES: u64 = 16 * 1024 * 1024;

pub(in crate::control) fn in_use(
    store: &Store<'_>,
    paths: &Paths,
    application: &str,
    deadline: Instant,
) -> Result<InUse, Fault> {
    let engine = engine(paths, deadline)?;
    let mut blocks = interfaces();
    blocks.extend(routes());
    blocks.extend(
        engine
            .iter()
            .flat_map(|(_, subnets)| subnets.iter().copied()),
    );
    blocks.extend(recorded_elsewhere(store, paths, application)?);
    blocks.sort_unstable();
    blocks.dedup();
    Ok(InUse { blocks, engine })
}

/// The network of each IPv4 address of an interface, and the address of the other end of a
/// link from one point to one point.
fn interfaces() -> Vec<Block> {
    let Ok(addresses) = nix::ifaddrs::getifaddrs() else {
        return Vec::new();
    };
    let mut blocks = Vec::new();
    for one in addresses {
        let ipv4 = |storage: &Option<nix::sys::socket::SockaddrStorage>| {
            storage
                .as_ref()?
                .as_sockaddr_in()
                .map(nix::sys::socket::SockaddrIn::ip)
        };
        let Some(address) = ipv4(&one.address) else {
            continue;
        };
        let prefix = ipv4(&one.netmask).map_or(32, |mask| {
            u8::try_from(u32::from(mask).leading_ones()).unwrap_or(32)
        });
        blocks.extend(Block::of(address, prefix));
        blocks.extend(ipv4(&one.destination).and_then(|peer| Block::of(peer, 32)));
    }
    blocks
}

/// The routes of each table of the machine, other than the default route. On a Mac the program
/// reads no route: the check sees the addresses of the Mac and the networks of the engine only.
#[cfg(target_os = "linux")]
fn routes() -> Vec<Block> {
    use std::io::Read as _;
    let mut trie = String::new();
    let read = fs::File::open("/proc/net/fib_trie")
        .and_then(|file| file.take(MAX_TRIE_BYTES).read_to_string(&mut trie));
    read.map_or_else(
        |_| Vec::new(),
        |_| crate::final_form::subnets::routes(&trie),
    )
}

#[cfg(not(target_os = "linux"))]
const fn routes() -> Vec<Block> {
    Vec::new()
}

/// The IPv4 subnets of each network of the engine, by its name. A network that goes away between
/// the list and the read fails the read once; the program then reads both again.
fn engine(paths: &Paths, deadline: Instant) -> Result<Vec<(String, Vec<Block>)>, Fault> {
    match engine_once(paths, deadline) {
        Err(Fault::CommandFailed) => engine_once(paths, deadline),
        other => other,
    }
}

fn engine_once(paths: &Paths, deadline: Instant) -> Result<Vec<(String, Vec<Block>)>, Fault> {
    check_socket(paths)?;
    let list = paths.docker(&["network", "ls", "--quiet", "--no-trunc"], &[]);
    let listed = process::capture_bounded(paths, &list, deadline, 65 * MAX_NETWORKS)?;
    let listed = String::from_utf8(listed).map_err(|_| invalid())?;
    let ids: Vec<&str> = listed.split_whitespace().collect();
    if ids.len() > MAX_NETWORKS || !ids.iter().all(|id| is_lower_hex(id, 64)) {
        return Err(invalid());
    }
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    check_socket(paths)?;
    let format = "{{.Name}} {{range .IPAM.Config}}{{.Subnet}} {{end}}";
    let inspect = paths.docker(&["network", "inspect", "--format", format], &ids);
    let networks = process::capture_bounded(paths, &inspect, deadline, 256 * 1024)?;
    let networks = String::from_utf8(networks).map_err(|_| invalid())?;
    Ok(crate::final_form::subnets::engine_networks(&networks))
}

/// Each subnet that the program recorded for a different application. A record that cannot be
/// read stops the plan, so that a subnet is never given two times on a guess; the log names that
/// application, whose record or folder the administrator removes (K10 Section 6.4.4).
fn recorded_elsewhere(
    store: &Store<'_>,
    paths: &Paths,
    application: &str,
) -> Result<Vec<Block>, Fault> {
    let mut blocks = Vec::new();
    for entry in fs::read_dir(&paths.root)? {
        let name = entry?.file_name();
        let Some(other) = name.to_str().filter(|name| is_uuid(name)) else {
            continue;
        };
        if other != application {
            let record = records::subnets(store, &paths.application(other)).inspect_err(|_| {
                eprintln!("application_apply subnet=record_unreadable application={other}");
            })?;
            blocks.extend(record.into_iter().map(|subnet| subnet.block));
        }
    }
    Ok(blocks)
}

/// Write each note of a network of a plan to the log of the program, after `line`, which names
/// the item and its application (K10 Section 6.4.4).
pub(in crate::control) fn log_notes(line: &str, notes: &[(String, Note)]) {
    for (network, note) in notes {
        eprintln!("{line} network={network} subnet={}", note.as_str());
    }
}

const fn invalid() -> Fault {
    Fault::Storage(std::io::ErrorKind::InvalidData)
}
