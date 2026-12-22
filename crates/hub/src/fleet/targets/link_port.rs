//! A hub loopback port that carries to one port of a computer on the link, for guacd, which
//! cannot reach a link address (HMD-048); the computer still decides which ports are open (HMD-049).
//!
//! The port carries only a connection from a socket of the hub's own OS user, as the gateway that
//! `anima-local-hub` starts is (SF-457): on a computer with more than one user, another user
//! cannot reach the computer through it. That check is on Linux only; on macOS and Windows any
//! program of the computer can connect while the port lives, and the far end has its own sign-in.

use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
};

use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
};

use super::{AddressPolicy, connect, on_link};

mod owner;

#[derive(Debug)]
pub struct LinkPort {
    local: SocketAddr,
    carrying: JoinHandle<()>,
}

impl LinkPort {
    /// `None` when `target` is not a link address or the hub has no link.
    ///
    /// # Errors
    /// When no loopback port can be taken.
    pub async fn open(policy: &AddressPolicy, target: SocketAddr) -> io::Result<Option<Self>> {
        if !(on_link(target.ip()) && policy.link_dial().is_some()) {
            return Ok(None);
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let local = listener.local_addr()?;
        let carrying = tokio::spawn(carry_all(listener, local, policy.clone(), target));
        Ok(Some(Self { local, carrying }))
    }

    #[must_use]
    pub const fn local(&self) -> SocketAddr {
        self.local
    }
}

impl Drop for LinkPort {
    /// Closes the port and each connection that it carries.
    fn drop(&mut self) {
        self.carrying.abort();
    }
}

/// Carries each connection to `port` from a loopback address until the port is dropped.
async fn carry_all(
    listener: TcpListener,
    port: SocketAddr,
    policy: AddressPolicy,
    target: SocketAddr,
) {
    let mut carried = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((local, peer)) = accepted else { return };
                if peer.ip().is_loopback() {
                    let policy = policy.clone();
                    carried.spawn(async move {
                        if let Some(local) = of_hub_user(local, peer, port).await {
                            carry(local, policy, target).await;
                        }
                    });
                }
            }
            Some(_) = carried.join_next(), if !carried.is_empty() => {}
        }
    }
}

/// `local` when its client end at `peer` is a socket of the hub's user. A connection of a
/// different user is closed first and then logged, with no address (LOG-007).
async fn of_hub_user(local: TcpStream, peer: SocketAddr, port: SocketAddr) -> Option<TcpStream> {
    if owner::of_hub_user(peer, port).await {
        return Some(local);
    }
    drop(local);
    tracing::warn!(
        domain = "sessions",
        "a connection to the hub's port of a link session is not of the hub's user; it is closed"
    );
    None
}

async fn carry(mut local: TcpStream, policy: AddressPolicy, target: SocketAddr) {
    // Small screen updates go out at once; the option fails only on a broken connection.
    if local.set_nodelay(true).is_err() {
        return;
    }
    if let Ok(mut far) = connect(&policy, target).await {
        let _ended = copy_bidirectional(&mut local, &mut far).await;
    }
}
