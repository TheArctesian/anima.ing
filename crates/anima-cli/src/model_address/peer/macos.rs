//! The reversed TCP connection and its host-side PID/UID, from the fixed lsof program.

use std::net::{IpAddr, SocketAddr};
use std::process::Stdio;

use tokio::io::AsyncReadExt as _;
use tokio::process::Command;

use super::{Endpoint, RuntimeTree, canonical};

const MAX_OUTPUT: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Owner {
    pid: u32,
    uid: u32,
}

pub(super) async fn uid(endpoint: Endpoint) -> Option<u32> {
    Some(owner_of(endpoint).await?.uid)
}

pub(super) async fn runtime(endpoint: Endpoint, tree: &RuntimeTree) -> bool {
    let RuntimeTree::Processes(processes) = tree;
    let Some(owner) = owner_of(endpoint).await else {
        return false;
    };
    if owner.uid != rustix::process::geteuid().as_raw() {
        return false;
    }
    let mut candidates = processes.iter().filter(|process| process.pid == owner.pid);
    let Some(process) = candidates.next() else {
        return false;
    };
    if candidates.next().is_some() {
        return false;
    }
    let pid = owner.pid.to_string();
    let mut ps = Command::new("/bin/ps");
    ps.args(["-o", "lstart=", "-p", &pid]);
    let start_matches = output(ps).await.is_some_and(|start| {
        !process.started.is_empty()
            && start
                .split_whitespace()
                .eq(process.started.split_whitespace())
    });
    start_matches && owner_of(endpoint).await == Some(owner)
}

async fn owner_of(endpoint: Endpoint) -> Option<Owner> {
    let restriction = match endpoint.local.ip() {
        IpAddr::V4(ip) => format!("-iTCP@{ip}:{}", endpoint.local.port()),
        IpAddr::V6(ip) => format!("-iTCP@[{ip}]:{}", endpoint.local.port()),
    };
    let mut lsof = Command::new("/usr/sbin/lsof");
    lsof.args([
        "-nP",
        "-a",
        &restriction,
        "-sTCP:ESTABLISHED",
        "-F",
        "pufnT",
    ]);
    found(&output(lsof).await?, endpoint)
}

async fn output(mut command: Command) -> Option<String> {
    let mut child = command
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()?
        .take(MAX_OUTPUT + 1)
        .read_to_end(&mut bytes)
        .await
        .ok()?;
    if u64::try_from(bytes.len()).ok()? > MAX_OUTPUT || !child.wait().await.ok()?.success() {
        return None;
    }
    String::from_utf8(bytes).ok()
}

#[derive(Default)]
struct File {
    endpoint: Option<Endpoint>,
    established: bool,
}

fn peer(text: &str) -> Option<Endpoint> {
    let (local, remote) = text.split_once("->")?;
    let address = |text: &str| text.parse::<SocketAddr>().ok().map(canonical);
    Some(Endpoint {
        local: address(local)?,
        remote: address(remote)?,
    })
}

fn record(
    found: &mut Option<Owner>,
    file: &File,
    identity: (Option<u32>, Option<u32>),
    endpoint: Endpoint,
) -> Option<()> {
    if file.endpoint == Some(endpoint) && file.established {
        let owner = Owner {
            pid: identity.0?,
            uid: identity.1?,
        };
        if owner.pid == 0 || found.replace(owner).is_some() {
            return None;
        }
    }
    Some(())
}

fn found(text: &str, endpoint: Endpoint) -> Option<Owner> {
    let mut found = None;
    let mut pid = None;
    let mut uid = None;
    let mut file = File::default();
    for line in text.lines() {
        let (tag, value) = line.split_at_checked(1)?;
        match tag {
            "p" => {
                record(&mut found, &file, (pid, uid), endpoint)?;
                pid = value.parse().ok();
                uid = None;
                file = File::default();
            }
            "u" => uid = value.parse().ok(),
            "f" => {
                record(&mut found, &file, (pid, uid), endpoint)?;
                file = File::default();
            }
            "n" => file.endpoint = peer(value),
            "T" if value == "ST=ESTABLISHED" => file.established = true,
            _ => {}
        }
    }
    record(&mut found, &file, (pid, uid), endpoint)?;
    found
}

#[cfg(test)]
mod tests;
