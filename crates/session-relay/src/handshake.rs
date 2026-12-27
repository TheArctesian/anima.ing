//! The handshake with the gateway up to `ready` (K4 Section 3, GW-010). Its `connect` holds the
//! credential: it is written once, then wiped, and never logged (WP-08 H-9, LOG-007). The gateway's
//! error text stays here (D-11).

use guac_protocol::{
    ConnectParams, DecodeError, Decoder, Handshake, HandshakeError, HandshakeStep, Instruction,
    MAX_INSTRUCTION_BYTES, encode,
};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use zeroize::{Zeroize, Zeroizing};

use crate::Desktop;

pub(crate) const READ_BYTES: usize = MAX_INSTRUCTION_BYTES;
/// Only Anima's gateway lists it: the client decodes the picture itself (RA-084).
pub const PASS_THROUGH: &str = "pass-through";
/// The VNC values that a gateway must list when one is sent.
const VNC_REQUIRED: [&str; 2] = ["cert-fingerprints", PASS_THROUGH];

/// Anyone who reaches guacd with this ID can join the session: it is never sent, logged or stored (GW-014).
#[expect(
    dead_code,
    reason = "GW-014: held for the tunnel's life and never read; session sharing, which would join with it, is deferred (R-111)"
)]
pub(crate) struct ConnectionId(String);

/// `after_ready` holds the instructions that arrived in the same read as `ready` (WP-08 H-5).
pub struct Connected<G> {
    pub(crate) stream: G,
    pub(crate) decoder: Decoder,
    pub(crate) after_ready: Vec<Instruction>,
    pub(crate) connection_id: ConnectionId,
}

impl<G> Connected<G> {
    /// The connection alone, to leave a gateway whose session never ran.
    pub fn into_stream(self) -> G {
        self.stream
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Fault {
    #[error("the gateway closed the connection during the handshake")]
    Closed,
    #[error("the gateway refused the handshake (status {status:?})")]
    Refused { status: Option<u16> },
    #[error("the gateway broke the handshake")]
    Broken,
    #[error("the gateway sent bytes that do not decode")]
    Garbled(#[source] DecodeError),
}

/// The caller sets the time limit.
///
/// # Errors
/// The gateway did not come to `ready`.
pub async fn handshake<G>(
    mut stream: G,
    desktop: Desktop,
    params: ConnectParams,
) -> Result<Connected<G>, Fault>
where
    G: AsyncRead + AsyncWrite + Unpin,
{
    // A gateway that does not know these would open a session without them.
    let required: Vec<&str> = VNC_REQUIRED
        .into_iter()
        .filter(|name| {
            let value = params.values.get(name);
            desktop == Desktop::Vnc && value.is_some_and(|value| !value.is_empty())
        })
        .collect();
    let (mut handshake, select) = Handshake::new(desktop.select(), params);
    send(&mut stream, vec![select]).await?;
    let mut decoder = Decoder::new();
    let mut buffer = vec![0; READ_BYTES];
    loop {
        let read = stream.read(&mut buffer).await.map_err(|_| Fault::Closed)?;
        if read == 0 {
            return Err(Fault::Closed);
        }
        let mut instructions = decoder
            .feed(&buffer[..read])
            .map_err(Fault::Garbled)?
            .into_iter();
        while let Some(instruction) = instructions.next() {
            let lists = |name: &&str| instruction.args.iter().any(|listed| listed == name);
            if instruction.opcode == "args" && !required.iter().all(lists) {
                return Err(Fault::Broken);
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
async fn send<G: AsyncWrite + Unpin>(
    stream: &mut G,
    instructions: Vec<Instruction>,
) -> Result<(), Fault> {
    for mut instruction in instructions {
        let wire = Zeroizing::new(encode(&instruction));
        instruction.args.iter_mut().for_each(Zeroize::zeroize);
        stream
            .write_all(wire.as_bytes())
            .await
            .map_err(|_| Fault::Closed)?;
    }
    Ok(())
}

fn refusal(error: &HandshakeError) -> Fault {
    match error {
        HandshakeError::Gateway { status, .. } => Fault::Refused { status: *status },
        _ => Fault::Broken,
    }
}
