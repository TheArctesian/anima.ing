//! The connection to the hub; a task of its own reads and decodes, so the session can wait on
//! other things at once without losing bytes.

use std::io;
use std::time::Duration;

use guac_protocol::{Decoder, Instruction, MAX_INSTRUCTION_BYTES, encode};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, WriteHalf};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout, timeout_at};
use zeroize::Zeroize as _;

/// Small, so a hub that sends faster than the session works is held back, not buffered.
const WAITING_INSTRUCTIONS: usize = 64;

/// What [`Hub::turn`] waited for.
pub(super) enum Heard {
    /// With the time when it was read: the session may take it later, while it draws what the device sent.
    Instruction(Instruction, Instant),
    /// The frame that waited to go out has gone: the next one may follow.
    FrameSent,
    Gone,
}

/// How much of a frame the hub has taken.
struct Sent {
    bytes: usize,
    /// When it took the last of them.
    at: Instant,
}

impl Sent {
    fn nothing() -> Self {
        Self {
            bytes: 0,
            at: Instant::now(),
        }
    }
}

pub(super) struct Hub<S> {
    write: WriteHalf<S>,
    /// The frame on its way out; empty when there is none.
    frame: Vec<u8>,
    sent: Sent,
    read: mpsc::Receiver<(Instruction, Instant)>,
    write_wait: Duration,
    reader: JoinHandle<()>,
}

impl<S> Drop for Hub<S> {
    /// The reader holds the connection's other half: it stops with the session.
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl<S> Hub<S>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    pub(super) fn new(stream: S, write_wait: Duration) -> Self {
        let (from_hub, write) = tokio::io::split(stream);
        let (sender, read) = mpsc::channel(WAITING_INSTRUCTIONS);
        let reader = tokio::spawn(decode(from_hub, sender));
        Self {
            write,
            frame: Vec::new(),
            sent: Sent::nothing(),
            read,
            write_wait,
            reader,
        }
    }

    /// The next instruction; `None` when the hub is gone. Safe to drop while waiting.
    pub(super) async fn next(&mut self) -> Option<Instruction> {
        self.read.recv().await.map(|(instruction, _)| instruction)
    }

    /// Waits for an instruction while the frame goes out, so a slow client's keys do not wait for its
    /// picture. Safe to drop while waiting.
    pub(super) async fn turn(&mut self) -> Heard {
        if self.sends_frame() {
            tokio::select! {
                read = self.read.recv() => heard(read),
                sent = send_rest(&mut self.write, &self.frame, &mut self.sent, self.write_wait) => {
                    if sent.is_err() {
                        return Heard::Gone;
                    }
                    self.frame.clear();
                    self.sent = Sent::nothing();
                    Heard::FrameSent
                }
            }
        } else {
            heard(self.read.recv().await)
        }
    }

    pub(super) const fn sends_frame(&self) -> bool {
        !self.frame.is_empty()
    }

    /// Takes a frame to send during the next turns; the caller has seen that none is on its way.
    pub(super) fn start_frame(&mut self, instructions: &[Instruction]) {
        debug_assert!(!self.sends_frame(), "one frame at a time");
        self.frame = wire(instructions).into_bytes();
        self.sent = Sent::nothing();
    }

    /// Sends the instructions now, after the frame on its way.
    pub(super) async fn send(&mut self, instructions: &[Instruction]) -> io::Result<()> {
        self.send_wire(wire(instructions).as_bytes()).await
    }

    pub(super) async fn send_wire(&mut self, wire: &[u8]) -> io::Result<()> {
        let frame = std::mem::take(&mut self.frame);
        write_unless_stalled(&mut self.write, &frame[self.sent.bytes..], self.write_wait).await?;
        self.sent = Sent::nothing();
        write_unless_stalled(&mut self.write, wire, self.write_wait).await
    }
}

fn heard(read: Option<(Instruction, Instant)>) -> Heard {
    read.map_or(Heard::Gone, |(instruction, at)| {
        Heard::Instruction(instruction, at)
    })
}

fn wire(instructions: &[Instruction]) -> String {
    instructions.iter().map(encode).collect()
}

/// Writes the rest of the frame. It notes each byte as it goes, so it can be dropped and called again;
/// a hub that takes no byte for `wait` has stopped reading.
async fn send_rest<W: AsyncWrite + Unpin>(
    to: &mut W,
    frame: &[u8],
    sent: &mut Sent,
    wait: Duration,
) -> io::Result<()> {
    while sent.bytes < frame.len() {
        let written = timeout_at(sent.at + wait, to.write(&frame[sent.bytes..])).await??;
        if written == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        sent.bytes += written;
        sent.at = Instant::now();
    }
    // A TLS connection keeps what it could not send at once: it goes out here.
    timeout_at(sent.at + wait, to.flush()).await?
}

/// A peer that takes no byte for `wait` has stopped reading; a slow peer that keeps taking
/// bytes is not cut off (K4 Section 5).
pub(super) async fn write_unless_stalled<W>(
    to: &mut W,
    mut bytes: &[u8],
    wait: Duration,
) -> io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    while !bytes.is_empty() {
        let written = match timeout(wait, to.write(bytes)).await {
            Ok(written) => written?,
            Err(_) => return Err(io::ErrorKind::TimedOut.into()),
        };
        if written == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        bytes = &bytes[written..];
    }
    // A TLS connection keeps what it could not send at once: it goes out here.
    match timeout(wait, to.flush()).await {
        Ok(flushed) => flushed,
        Err(_) => Err(io::ErrorKind::TimedOut.into()),
    }
}

async fn decode<R: AsyncRead + Unpin>(
    mut from_hub: R,
    sender: mpsc::Sender<(Instruction, Instant)>,
) {
    let mut decoder = Decoder::new();
    let mut buffer = vec![0; MAX_INSTRUCTION_BYTES];
    while let Ok(count @ 1..) = from_hub.read(&mut buffer).await {
        let at = Instant::now();
        let fed = decoder.feed(&buffer[..count]);
        // The bytes may be a `connect` or a part of a credential's answer.
        buffer[..count].zeroize();
        let Ok(instructions) = fed else { return };
        for instruction in instructions {
            if sender.send((instruction, at)).await.is_err() {
                return;
            }
        }
    }
}
