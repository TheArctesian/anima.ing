//! Peer checks for the exact open TCP stream, before either caller's credentials are read or sent.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::time::Duration;

use tokio::net::TcpStream;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;

const PATIENCE: Duration = Duration::from_secs(5);

/// The process tree recorded for one ready runtime by the local daemon.
pub(super) enum RuntimeTree {
    #[cfg(target_os = "linux")]
    Cgroup(PathBuf),
    #[cfg(target_os = "macos")]
    Processes(Vec<RuntimeProcess>),
}

#[cfg(target_os = "macos")]
pub(super) struct RuntimeProcess {
    pub pid: u32,
    pub started: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Endpoint {
    local: SocketAddr,
    remote: SocketAddr,
}

fn canonical(address: SocketAddr) -> SocketAddr {
    SocketAddr::new(address.ip().to_canonical(), address.port())
}

fn loopback(address: SocketAddr) -> bool {
    matches!(
        address.ip(),
        IpAddr::V4(Ipv4Addr::LOCALHOST) | IpAddr::V6(Ipv6Addr::LOCALHOST)
    ) && address.port() != 0
}

impl Endpoint {
    fn peer(stream: &TcpStream) -> Option<Self> {
        let local = canonical(stream.peer_addr().ok()?);
        let remote = canonical(stream.local_addr().ok()?);
        (loopback(local) && loopback(remote)).then_some(Self { local, remote })
    }
}

/// The accept gate. The UID is the owner of the actual connecting loopback socket.
pub(super) async fn same_user(stream: &TcpStream) -> bool {
    let Some(endpoint) = Endpoint::peer(stream) else {
        return false;
    };
    tokio::time::timeout(PATIENCE, system::uid(endpoint))
        .await
        .ok()
        .flatten()
        .is_some_and(|owner| owner == rustix::process::geteuid().as_raw())
}

/// Verify the runtime that accepted this exact connection. The caller must use this same
/// stream after verification rather than connect again or give it to a connection pool.
pub(super) async fn runtime(stream: &TcpStream, tree: &RuntimeTree) -> bool {
    let Some(endpoint) = Endpoint::peer(stream) else {
        return false;
    };
    tokio::time::timeout(PATIENCE, system::runtime(endpoint, tree))
        .await
        .is_ok_and(std::convert::identity)
}

#[cfg(test)]
mod tests;

/// Ollama's Linux service normally runs under a dedicated system account.
pub(super) async fn runtime_owner(stream: &TcpStream, ollama: bool) -> bool {
    if same_user(stream).await {
        return true;
    }
    if !ollama || !cfg!(target_os = "linux") {
        return false;
    }
    let Some(endpoint) = Endpoint::peer(stream) else {
        return false;
    };
    let Some(owner) = system::uid(endpoint).await else {
        return false;
    };
    tokio::fs::read_to_string("/etc/passwd")
        .await
        .is_ok_and(|users| {
            users.lines().any(|line| {
                line.starts_with("ollama:")
                    && line
                        .split(':')
                        .nth(2)
                        .and_then(|uid| uid.parse::<u32>().ok())
                        == Some(owner)
            })
        })
}
