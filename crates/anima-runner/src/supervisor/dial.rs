//! The dial of the supervisor (K12 Sections 4.1 and 4.2): it connects to the socket of the hub,
//! closes the connection unless the kernel names the hub user as the peer, and then proves itself
//! and checks the proof of the hub.

use std::{io, path::Path};

use anima_runner_channel::{
    handshake::{self, Distrust},
    message::Version,
    proof::Token,
};
use tokio::net::UnixStream;

/// Why a dial gave no channel. No variant holds a value of the handshake.
#[derive(Debug, thiserror::Error)]
pub enum DialError {
    #[error("the socket of the hub cannot be reached ({0:?})")]
    Socket(io::ErrorKind),
    #[error("the hub was not trusted: {0}")]
    Distrust(Distrust),
}

/// Connects to `socket`, checks that its peer is `hub_user`, and runs the handshake.
///
/// # Errors
/// [`DialError`]; the connection is closed.
pub async fn dial(
    socket: &Path,
    hub_user: u32,
    token: &Token,
    version: &Version,
) -> Result<(UnixStream, Version), DialError> {
    let mut stream = UnixStream::connect(socket)
        .await
        .map_err(|error| DialError::Socket(error.kind()))?;
    let peer = stream
        .peer_cred()
        .map_err(|error| DialError::Socket(error.kind()))?;
    if peer.uid() != hub_user {
        return Err(DialError::Distrust(Distrust::Peer));
    }
    let hub = handshake::prove(&mut stream, token, version)
        .await
        .map_err(DialError::Distrust)?;
    Ok((stream, hub))
}
