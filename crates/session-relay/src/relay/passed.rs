//! The VNC stream of a session whose viewer decodes the picture of a Mac itself (RA-084, K4 Section 4).
//! The client's side is binary messages and the gateway's side is `vnc` instructions; the hub reads
//! neither. The gateway checks each message of the viewer.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use guac_protocol::Instruction;

use super::{GatewayStep, Relay, gateway::gateway_fault};
use crate::{Cause, Picture};

pub(super) const VNC: &str = "vnc";
/// In base64 this fits one Guacamole instruction.
const PIECE_BYTES: usize = 6000;

impl Relay {
    /// The viewer's bytes for the gateway; `None` in a session that draws, which has no binary message.
    pub(crate) fn on_viewer(&self, bytes: &[u8]) -> Option<Vec<Instruction>> {
        (self.policy.picture == Picture::Passed).then(|| {
            bytes
                .chunks(PIECE_BYTES)
                .map(|piece| Instruction::new(VNC, [STANDARD.encode(piece)]))
                .collect()
        })
    }

    /// The device's bytes for the viewer. A gap would garble each later byte, so the session ends.
    pub(super) fn on_picture(&self, i: &Instruction) -> GatewayStep {
        if self.policy.picture == Picture::Drawn {
            return GatewayStep::Drop;
        }
        match i.args.as_slice() {
            [bytes] => STANDARD.decode(bytes).ok(),
            _ => None,
        }
        .map_or_else(
            || GatewayStep::End {
                send: gateway_fault(),
                cause: Cause::GatewayError,
            },
            GatewayStep::Picture,
        )
    }
}
