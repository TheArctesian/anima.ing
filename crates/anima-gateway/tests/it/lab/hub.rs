//! The hub's side of one session with the gateway over TCP: the handshake, the frames that it
//! draws and answers as a client does, the clipboard that comes back, and the operator's input.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::time::Duration;

use base64::Engine as _;
use guac_protocol::{
    ArgValues, ConnectParams, Decoder, Display, Handshake, HandshakeStep, Instruction, encode,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout_at};

use super::servers::Server;
use crate::drawn::Drawn;

/// The stream of clipboard text from the gateway; images use stream 0 (`session/input.rs`).
const CLIPBOARD_STREAM: &str = "1";
/// The stream of the clipboard text that the hub sends.
const PASTE_STREAM: &str = "4";
const ENTER: u32 = 0xff0d;

pub(crate) struct Hub {
    stream: TcpStream,
    decoder: Decoder,
    waiting: VecDeque<Instruction>,
    pub(crate) drawn: Drawn,
    /// When each frame came: the time its `sync` was read.
    pub(crate) frames: Vec<Instant>,
    /// Each clipboard text that the gateway sent.
    pub(crate) copied: Vec<String>,
    copying: Option<Vec<u8>>,
    /// The `error` or `disconnect` that ended the session.
    pub(crate) end: Option<Instruction>,
    /// Whether the gateway asked for a credential that the hub did not send (`required`).
    pub(crate) asked: bool,
    pub(crate) closed: bool,
}

/// What the hub sends in `connect` for `server` at `address`, with `pin` as `cert-fingerprints`.
pub(crate) fn values(server: &Server, address: SocketAddr, pin: &str) -> ArgValues {
    let mut values = ArgValues::new();
    values.set("hostname", address.ip().to_string());
    values.set("port", address.port().to_string());
    values.set("username", server.username.unwrap_or_default());
    values.set("password", server.password.unwrap_or_default());
    values.set("cert-fingerprints", pin);
    if server.rdp {
        values.set("security", "tls");
        values.set("resize-method", "display-update");
    }
    values
}

impl Hub {
    /// The handshake as the hub does it. `Err` holds the `error` that refused it.
    pub(crate) async fn open(
        stream: TcpStream,
        protocol: &str,
        values: ArgValues,
        (width, height): (u32, u32),
    ) -> Result<Self, Instruction> {
        let mut hub = Self {
            stream,
            decoder: Decoder::new(),
            waiting: VecDeque::new(),
            drawn: Drawn::default(),
            frames: Vec::new(),
            copied: Vec::new(),
            copying: None,
            end: None,
            asked: false,
            closed: false,
        };
        let params = ConnectParams {
            display: Display {
                width,
                height,
                dpi: 96,
            },
            timezone: "UTC".to_owned(),
            name: "operator".to_owned(),
            audio: &[],
            video: &[],
            values,
        };
        let (mut handshake, select) = Handshake::new(protocol, params);
        hub.send(&select).await;
        loop {
            let instruction = hub.read().await.expect("the gateway answers the handshake");
            if instruction.opcode == "error" {
                return Err(instruction);
            }
            match handshake
                .on_instruction(instruction)
                .expect("a handshake the hub accepts")
            {
                HandshakeStep::Send(instructions) => {
                    for instruction in &instructions {
                        hub.send(instruction).await;
                    }
                }
                HandshakeStep::Ready { .. } => return Ok(hub),
            }
        }
    }

    pub(crate) async fn send(&mut self, instruction: &Instruction) {
        // A gateway that closed is seen by the next read.
        let _ = self.stream.write_all(encode(instruction).as_bytes()).await;
    }

    /// The next instruction, with no time limit; `None` once the gateway closed.
    async fn read(&mut self) -> Option<Instruction> {
        self.read_before(Instant::now() + Duration::from_secs(30))
            .await
    }

    async fn read_before(&mut self, end: Instant) -> Option<Instruction> {
        let mut buffer = vec![0; 64 * 1024];
        while self.waiting.is_empty() {
            match timeout_at(end, self.stream.read(&mut buffer)).await {
                Err(_) => return None,
                Ok(Ok(count @ 1..)) => {
                    let decoded = self.decoder.feed(&buffer[..count]);
                    self.waiting.extend(decoded.expect("the hub decodes it"));
                }
                Ok(_) => {
                    self.closed = true;
                    return None;
                }
            }
        }
        self.waiting.pop_front()
    }

    /// Takes what the gateway sends until `done` holds; `false` when `limit` passed first or the
    /// gateway closed.
    pub(crate) async fn until(&mut self, limit: Duration, done: impl Fn(&Self) -> bool) -> bool {
        let end = Instant::now() + limit;
        while !done(self) {
            let Some(instruction) = self.read_before(end).await else {
                return done(self);
            };
            self.take(instruction).await;
        }
        true
    }

    /// Takes what the gateway sends for `time`.
    pub(crate) async fn listen(&mut self, time: Duration) {
        self.until(time, |hub| hub.closed).await;
    }

    async fn take(&mut self, instruction: Instruction) {
        let stream = instruction.args.first().map(String::as_str);
        match (instruction.opcode.as_str(), stream) {
            ("sync", _) => {
                self.drawn.receive(std::slice::from_ref(&instruction));
                self.frames.push(Instant::now());
                self.send(&instruction).await;
            }
            ("clipboard", Some(CLIPBOARD_STREAM)) => self.copying = Some(Vec::new()),
            ("blob", Some(CLIPBOARD_STREAM)) => {
                let blob = instruction.args.get(1).map_or("", String::as_str);
                let bytes = base64::engine::general_purpose::STANDARD.decode(blob);
                let copying = self.copying.as_mut().expect("a clipboard stream");
                copying.extend(bytes.expect("base64"));
            }
            ("end", Some(CLIPBOARD_STREAM)) => {
                let bytes = self.copying.take().expect("a clipboard stream");
                self.copied
                    .push(String::from_utf8(bytes).expect("UTF-8 text"));
            }
            ("size" | "copy" | "rect" | "cfill" | "img" | "blob" | "end", _) => {
                self.drawn.receive(std::slice::from_ref(&instruction));
            }
            ("error" | "disconnect", _) => self.end = Some(instruction),
            ("required", _) => self.asked = true,
            _ => {}
        }
    }

    /// The size of the picture that the client shows.
    pub(crate) fn size(&self) -> (usize, usize) {
        let width = self.drawn.width.max(1);
        (self.drawn.width, self.drawn.rgb.len() / 3 / width)
    }

    pub(crate) fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let at = (y * self.drawn.width + x) * 3;
        [
            self.drawn.rgb[at],
            self.drawn.rgb[at + 1],
            self.drawn.rgb[at + 2],
        ]
    }

    pub(crate) async fn point(&mut self, x: usize, y: usize) {
        let mouse = Instruction::new("mouse", [x.to_string(), y.to_string(), "0".to_owned()]);
        self.send(&mouse).await;
    }

    pub(crate) async fn press(&mut self, keysym: u32, pressed: bool) {
        let key = Instruction::new("key", [keysym.to_string(), u8::from(pressed).to_string()]);
        self.send(&key).await;
    }

    /// Types `text` key by key: a character of Latin-1 is its own keysym, a new line is Enter.
    pub(crate) async fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            let keysym = if character == '\n' {
                ENTER
            } else {
                u32::from(character)
            };
            self.press(keysym, true).await;
            self.press(keysym, false).await;
            self.listen(Duration::from_millis(8)).await;
        }
    }

    /// Sends `text` as the client's clipboard.
    pub(crate) async fn paste(&mut self, text: &str) {
        let blob = base64::engine::general_purpose::STANDARD.encode(text);
        self.send(&Instruction::new("clipboard", [PASTE_STREAM, "text/plain"]))
            .await;
        self.send(&Instruction::new("blob", [PASTE_STREAM.to_owned(), blob]))
            .await;
        self.send(&Instruction::new("end", [PASTE_STREAM])).await;
    }

    /// The client's view changed size (K4 Section 4).
    pub(crate) async fn view(&mut self, width: usize, height: usize) {
        let size = Instruction::new("size", [width.to_string(), height.to_string()]);
        self.send(&size).await;
    }
}
