//! A session whose viewer decodes the picture of a Mac itself (RA-084): the gateway signed in, so
//! the account never leaves it (SEC-005), and passes the VNC stream in `vnc` instructions.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use guac_protocol::Instruction;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, ReadHalf, WriteHalf};

use super::hub::{Heard, Hub, write_unless_stalled};
use super::opening::{Connection, SignedIn, refuse};
use super::{Ended, Settings, status};
use crate::vnc::viewer::{Permitted, Viewer};

const VNC: &str = "vnc";
const READ_BYTES: usize = 48 * 1024;
/// In base64 this fits one Guacamole instruction.
const PIECE_BYTES: usize = 6000;

const BANNER: &[u8; 12] = b"RFB 003.889\n";
/// What the viewer hears before the device's own bytes: Apple's version, one sign-in method that asks
/// for nothing (RFC 6143 Section 7.2.1), and that it succeeded.
const GREETING: [u8; 18] = *b"RFB 003.889\n\x01\x01\0\0\0\0";
/// What the viewer answers: the version, the method and one byte that opens the init exchange.
const ANSWER_BYTES: usize = BANNER.len() + 2;
/// Share the screen; the higher bit asks a Mac what it can do.
const SHARED: [u8; 2] = [0x01, 0x81];

pub(super) async fn run<S>(hub: &mut Hub<S>, signed_in: SignedIn, settings: &Settings) -> Ended
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let allowed = signed_in.allowed;
    // The device's clipboard is inside the stream, where the gateway does not look for it, so a session
    // that keeps it back (RA-033) goes by the drawn picture.
    if !signed_in.apple_server || !allowed.copy {
        return refuse(hub, status::UPSTREAM_ERROR, Ended::NotPassed).await;
    }
    let (from_device, to_device) = tokio::io::split(signed_in.device);
    if hub.send(&pieces(&GREETING)).await.is_err() {
        return Ended::ByHub;
    }
    let mut passing = Passing {
        hub,
        to_device,
        answer: Vec::with_capacity(ANSWER_BYTES),
        viewer: Viewer::new(Permitted {
            input: signed_in.input,
            paste: allowed.paste,
        }),
        settings,
    };
    let ended = passing.pass(from_device).await;
    let release = passing.viewer.release();
    // The end stands whether or not the device still hears of it.
    let _ = passing.write(&release).await;
    match ended {
        Ended::ViewerFault => refuse(passing.hub, status::CLIENT_BAD_REQUEST, ended).await,
        Ended::ByDevice => {
            let disconnect = Instruction::new("disconnect", Vec::<String>::new());
            let _ = passing.hub.send(&[disconnect]).await;
            ended
        }
        ended => ended,
    }
}

struct Passing<'a, S> {
    hub: &'a mut Hub<S>,
    to_device: WriteHalf<Connection>,
    /// The viewer's answer to the greeting, until it is whole.
    answer: Vec<u8>,
    viewer: Viewer,
    settings: &'a Settings,
}

impl<S> Passing<'_, S>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    /// The device is read only when the hub took its last bytes, so a slow client slows the Mac, which
    /// then sends a smaller picture.
    async fn pass(&mut self, mut from_device: ReadHalf<Connection>) -> Ended {
        let mut buffer = vec![0; READ_BYTES];
        loop {
            let sends = self.hub.sends_frame();
            tokio::select! {
                heard = self.hub.turn() => match heard {
                    Heard::Instruction(instruction, _) => {
                        if let Err(ended) = self.on_hub(&instruction).await {
                            return ended;
                        }
                    }
                    Heard::FrameSent => {}
                    Heard::Gone => return Ended::ByHub,
                },
                read = from_device.read(&mut buffer), if !sends => match read {
                    Ok(count @ 1..) => self.hub.start_frame(&pieces(&buffer[..count])),
                    _ => return Ended::ByDevice,
                },
            }
        }
    }

    async fn on_hub(&mut self, instruction: &Instruction) -> Result<(), Ended> {
        match (instruction.opcode.as_str(), instruction.args.as_slice()) {
            ("disconnect", _) => Err(Ended::ByHub),
            (VNC, [bytes]) => {
                let bytes = STANDARD.decode(bytes).map_err(|_| Ended::ViewerFault)?;
                self.on_viewer(&bytes).await
            }
            _ => Ok(()),
        }
    }

    async fn on_viewer(&mut self, bytes: &[u8]) -> Result<(), Ended> {
        let left = ANSWER_BYTES - self.answer.len();
        let (answer, messages) = bytes.split_at(left.min(bytes.len()));
        if !answer.is_empty() {
            self.answer.extend_from_slice(answer);
            if self.answer.len() < ANSWER_BYTES {
                return Ok(());
            }
            let shared = self.answer[ANSWER_BYTES - 1];
            let known = self.answer.starts_with(BANNER) && self.answer[BANNER.len()] == 1;
            if !known || !SHARED.contains(&shared) {
                return Err(Ended::ViewerFault);
            }
            self.write(&[shared]).await?;
        }
        let to_device = self
            .viewer
            .receive(messages)
            .map_err(|_| Ended::ViewerFault)?;
        self.write(&to_device).await
    }

    async fn write(&mut self, bytes: &[u8]) -> Result<(), Ended> {
        write_unless_stalled(&mut self.to_device, bytes, self.settings.write_wait)
            .await
            .map_err(|_| Ended::ByDevice)
    }
}

fn pieces(bytes: &[u8]) -> Vec<Instruction> {
    bytes
        .chunks(PIECE_BYTES)
        .map(|piece| Instruction::new(VNC, [STANDARD.encode(piece)]))
        .collect()
}
