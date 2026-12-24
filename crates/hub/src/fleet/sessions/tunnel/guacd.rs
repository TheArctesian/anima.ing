//! The hub's connection to guacd up to `ready` (K4 Section 3, GW-010).
//! The handshake's `connect` holds the credential: it is written once, then wiped, and never
//! logged (WP-08 H-9, LOG-007). guacd's error text stays here (D-11).

use guac_protocol::{
    ConnectParams, Decoder, Handshake, HandshakeError, HandshakeStep, Instruction,
    MAX_INSTRUCTION_BYTES, encode,
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpStream,
    time::timeout,
};
use zeroize::{Zeroize, Zeroizing};

use super::{arguments::PASS_THROUGH, opening::NotOpened, route::Timing};

pub(super) const READ_BYTES: usize = MAX_INSTRUCTION_BYTES;

/// The VNC values that a gateway must list when the hub sends one.
const VNC_REQUIRED: [&str; 2] = ["cert-fingerprints", PASS_THROUGH];

/// Anyone who reaches guacd with this ID can join the session: it is never sent, logged or stored (GW-014).
#[expect(
    dead_code,
    reason = "GW-014: held for the tunnel's life and never read; session sharing, which would join with it, is deferred (R-111)"
)]
pub(super) struct ConnectionId(String);

/// `after_ready` holds the instructions that arrived in the same read as `ready` (WP-08 H-5).
pub(super) struct Connected {
    pub(super) stream: TcpStream,
    pub(super) decoder: Decoder,
    pub(super) after_ready: Vec<Instruction>,
    pub(super) connection_id: ConnectionId,
}

pub(super) async fn connect(
    address: &str,
    protocol: &'static str,
    params: ConnectParams,
    timing: Timing,
) -> Result<Connected, NotOpened> {
    let stream = timeout(timing.connect, TcpStream::connect(address))
        .await
        .map_err(|_| NotOpened::Unreachable)?
        .map_err(|_| NotOpened::Unreachable)?;
    // Keystrokes and screen updates are small; Nagle would hold them back.
    stream
        .set_nodelay(true)
        .map_err(|_| NotOpened::Unreachable)?;
    timeout(timing.handshake, handshake(stream, protocol, params))
        .await
        .map_err(|_| NotOpened::HandshakeTimeout)?
}

async fn handshake(
    mut stream: TcpStream,
    protocol: &'static str,
    params: ConnectParams,
) -> Result<Connected, NotOpened> {
    // A gateway that does not know these would open a session without them.
    let required: Vec<&str> = VNC_REQUIRED
        .into_iter()
        .filter(|name| {
            let value = params.values.get(name);
            protocol == "vnc" && value.is_some_and(|value| !value.is_empty())
        })
        .collect();
    let (mut handshake, select) = Handshake::new(protocol, params);
    send(&mut stream, vec![select]).await?;
    let mut decoder = Decoder::new();
    let mut buffer = vec![0; READ_BYTES];
    loop {
        let read = stream
            .read(&mut buffer)
            .await
            .map_err(|_| NotOpened::GatewayClosed)?;
        if read == 0 {
            return Err(NotOpened::GatewayClosed);
        }
        let mut instructions = decoder
            .feed(&buffer[..read])
            .map_err(NotOpened::Garbled)?
            .into_iter();
        while let Some(instruction) = instructions.next() {
            let lists = |name: &&str| instruction.args.iter().any(|listed| listed == name);
            if instruction.opcode == "args" && !required.iter().all(lists) {
                return Err(NotOpened::Broken);
            }
            match handshake
                .on_instruction(instruction)
                .map_err(|error| refusal(&error))?
            {
                HandshakeStep::Send(reply) => send(&mut stream, reply).await?,
                HandshakeStep::Ready { connection_id } => {
                    return Ok(Connected {
                        stream,
                        decoder,
                        after_ready: instructions.collect(),
                        connection_id: ConnectionId(connection_id),
                    });
                }
            }
        }
    }
}

/// The `ArgValues` copy inside the handshake is not wiped (guac-protocol issue #1).
async fn send(stream: &mut TcpStream, instructions: Vec<Instruction>) -> Result<(), NotOpened> {
    for mut instruction in instructions {
        let wire = Zeroizing::new(encode(&instruction));
        instruction.args.iter_mut().for_each(Zeroize::zeroize);
        stream
            .write_all(wire.as_bytes())
            .await
            .map_err(|_| NotOpened::GatewayClosed)?;
    }
    Ok(())
}

fn refusal(error: &HandshakeError) -> NotOpened {
    match error {
        HandshakeError::Gateway { status, .. } => NotOpened::Refused { status: *status },
        _ => NotOpened::Broken,
    }
}
