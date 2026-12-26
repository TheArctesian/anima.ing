use std::time::Duration;

use anima_gateway::session::{Ended, Settings, serve};
use guac_protocol::{
    ArgValues, ConnectParams, Decoder, Display, Handshake, HandshakeStep, Instruction, encode,
};
use tokio::io::{
    AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, DuplexStream, duplex,
};
use tokio::task::JoinHandle;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(10);

pub(crate) struct HubSide<S> {
    stream: S,
    decoder: Decoder,
    waiting: std::collections::VecDeque<Instruction>,
    /// The mimetypes of `video` in the handshake.
    pub(crate) video: &'static [&'static str],
}

impl<S: AsyncRead + AsyncWrite + Unpin> HubSide<S> {
    pub(crate) fn on(stream: S) -> Self {
        Self {
            stream,
            decoder: Decoder::new(),
            waiting: std::collections::VecDeque::new(),
            video: &[],
        }
    }

    pub(crate) async fn send(&mut self, instruction: &Instruction) {
        self.stream
            .write_all(encode(instruction).as_bytes())
            .await
            .expect("sent to the gateway");
    }

    pub(crate) async fn try_send(&mut self, instruction: &Instruction) -> bool {
        self.stream
            .write_all(encode(instruction).as_bytes())
            .await
            .is_ok()
    }

    pub(crate) async fn next(&mut self) -> Option<Instruction> {
        let mut buffer = [0; 8192];
        while self.waiting.is_empty() {
            let count = timeout(WAIT, self.stream.read(&mut buffer))
                .await
                .expect("the gateway answers in time")
                .ok()?;
            if count == 0 {
                return None;
            }
            self.waiting.extend(
                self.decoder
                    .feed(&buffer[..count])
                    .expect("the hub decodes it"),
            );
        }
        self.waiting.pop_front()
    }

    pub(crate) async fn is_quiet_for(&mut self, time: Duration) -> bool {
        if !self.waiting.is_empty() {
            return false;
        }
        let mut buffer = [0; 8192];
        match timeout(time, self.stream.read(&mut buffer)).await {
            Err(_) => true,
            Ok(read) => {
                let count = read.unwrap_or(0);
                self.waiting.extend(
                    self.decoder
                        .feed(&buffer[..count])
                        .expect("the hub decodes it"),
                );
                false
            }
        }
    }

    pub(crate) async fn next_of(&mut self, opcode: &str) -> Instruction {
        loop {
            let instruction = self
                .next()
                .await
                .unwrap_or_else(|| panic!("the gateway closed before `{opcode}`"));
            if instruction.opcode == opcode {
                return instruction;
            }
        }
    }

    pub(crate) async fn open(
        &mut self,
        protocol: &str,
        values: ArgValues,
    ) -> Result<String, Instruction> {
        let params = ConnectParams {
            display: Display {
                width: 800,
                height: 600,
                dpi: 96,
            },
            timezone: "UTC".to_owned(),
            name: "operator".to_owned(),
            audio: &[],
            video: self.video,
            values,
        };
        let (mut handshake, select) = Handshake::new(protocol, params);
        self.send(&select).await;
        loop {
            let instruction = self
                .next()
                .await
                .expect("the gateway answers the handshake");
            if instruction.opcode == "error" {
                return Err(instruction);
            }
            match handshake
                .on_instruction(instruction)
                .expect("a handshake the hub accepts")
            {
                HandshakeStep::Send(instructions) => {
                    for instruction in &instructions {
                        self.send(instruction).await;
                    }
                }
                HandshakeStep::Ready { connection_id } => return Ok(connection_id),
            }
        }
    }
}

pub(crate) fn session(settings: Settings) -> (HubSide<DuplexStream>, JoinHandle<Ended>) {
    session_over(1 << 20, settings)
}

/// A session whose hub holds at most `pipe` bytes that it has not read.
pub(crate) fn session_over(
    pipe: usize,
    settings: Settings,
) -> (HubSide<DuplexStream>, JoinHandle<Ended>) {
    let (hub, gateway) = duplex(pipe);
    let served = tokio::spawn(async move { serve(gateway, "$test", &settings).await });
    (HubSide::on(hub), served)
}

pub(crate) fn values(address: std::net::SocketAddr, extra: &[(&str, &str)]) -> ArgValues {
    let mut values = ArgValues::new();
    values.set("hostname", address.ip().to_string());
    values.set("port", address.port().to_string());
    for (name, value) in extra {
        values.set(*name, *value);
    }
    values
}
