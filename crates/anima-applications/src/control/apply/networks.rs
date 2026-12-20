//! What a new subnet of a project must not overlap (contract K10 Section 6.4.4, HOST-069): the
//! addresses and the routes of the machine, the networks of the engine and the subnets of the
//! other applications. Read directly before the plan of a start.
use std::{fs, time::Instant};

use crate::{
    Paths,
    execution::{Fault, check_socket, files::Store, process},
    final_form::subnets::Block,
    forms::{is_lower_hex, is_uuid},
};

use super::records;

/// The most networks of the engine that the program reads.
const MAX_NETWORKS: usize = 1024;

pub(in crate::control) fn in_use(
    store: &Store<'_>,
    paths: &Paths,
    application: &str,
    deadline: Instant,
) -> Result<Vec<Block>, Fault> {
    let mut blocks = interfaces();
    blocks.extend(routes());
    blocks.extend(engine(paths, deadline)?);
    blocks.extend(recorded_elsewhere(store, paths, application)?);
    blocks.sort_unstable();
    blocks.dedup();
    Ok(blocks)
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

/// The routes of the main table, other than the default route. The engine of a Mac is in a
/// virtual machine, whose routes the program cannot read.
#[cfg(target_os = "linux")]
fn routes() -> Vec<Block> {
    fs::read_to_string("/proc/net/route").map_or_else(
        |_| Vec::new(),
        |table| crate::final_form::subnets::routes(&table),
    )
}

#[cfg(not(target_os = "linux"))]
const fn routes() -> Vec<Block> {
    Vec::new()
}

/// The IPv4 subnet of each network of the engine. A network that goes away between the list and
/// the read fails the read once; the program then reads both again.
fn engine(paths: &Paths, deadline: Instant) -> Result<Vec<Block>, Fault> {
    match engine_once(paths, deadline) {
        Err(Fault::CommandFailed) => engine_once(paths, deadline),
        other => other,
    }
}

fn engine_once(paths: &Paths, deadline: Instant) -> Result<Vec<Block>, Fault> {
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
    let format = "{{range .IPAM.Config}}{{.Subnet}} {{end}}";
    let inspect = paths.docker(&["network", "inspect", "--format", format], &ids);
    let subnets = process::capture_bounded(paths, &inspect, deadline, 256 * 1024)?;
    let subnets = String::from_utf8(subnets).map_err(|_| invalid())?;
    Ok(subnets
        .split_whitespace()
        .filter_map(Block::parse)
        .collect())
}

/// Each subnet that the program recorded for a different application. A record that cannot be
/// read stops the plan, so that a subnet is never given two times on a guess.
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
            let record = records::subnets(store, &paths.application(other))?;
            blocks.extend(record.into_iter().map(|subnet| subnet.block));
        }
    }
    Ok(blocks)
}

const fn invalid() -> Fault {
    Fault::Storage(std::io::ErrorKind::InvalidData)
}
