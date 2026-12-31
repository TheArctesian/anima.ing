//! The open tunnel (K4 Sections 4 and 5). Each `select!` branch is cancel safe, writes happen in
//! the branch body under `writes`' limits, and no lock is held. Messages to the client go out in a
//! branch of their own, so a slow client's keys do not wait for its picture. Memory is bounded: one
//! read buffer, one partial instruction per decoder, one 64 KiB client message at a time, and the
//! messages of one read, because the gateway is read only when they have gone.

use std::io;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{StreamExt as _, stream::SplitStream};
use guac_protocol::{Decoder, Instruction, encode};
use tokio::{
    io::AsyncReadExt as _,
    net::TcpStream,
    time::{Instant, sleep_until},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    super::{
        ending::{Cause, End, GATEWAY_LOST},
        gateway::{gateway_lag, tunnel_opened},
        guacd::{ConnectionId, READ_BYTES},
        opening::Opened,
        relay::{ClientStep, GatewayStep, Relay},
        route::Timing,
    },
    outbox::Outbox,
    writes::{leave_gateway, write_gateway},
};
use crate::fleet::sessions::{EndCause, Tunnel, end::unreadable, quiet::Quiet, upgrade::close};

pub(super) async fn relay(
    client: WebSocket,
    opened: Opened,
    tunnel: &mut Tunnel,
    timing: Timing,
) -> End {
    // The port that carries guacd to a computer on the link stays open until the relay ends.
    let Opened {
        connected,
        policy,
        carried: _carried,
        link_address,
    } = opened;
    if let Some(address) = link_address {
        tunnel.through_link(address);
    }
    let now = Instant::now();
    let (to_client, client) = client.split();
    let mut link = Link {
        client,
        outbox: Outbox::new(to_client, timing.client_idle),
        gateway: connected.stream,
        tunnel,
        from_client: Decoder::new(),
        from_gateway: connected.decoder,
        relay: Relay::new(policy),
        timing,
        buffer: vec![0; READ_BYTES],
        gateway_quiet: Quiet::new(timing.gateway_silence, now),
        client_quiet: Quiet::new(timing.client_idle, now),
        told_gateway: false,
        _connection_id: connected.connection_id,
    };
    let end = link.run(connected.after_ready).await;
    link.close(end.cause).await;
    end
}

enum Turn {
    Signalled(EndCause),
    Client(Option<Result<Message, axum::Error>>),
    /// Each message that waited for the client has gone.
    Told(Result<(), End>),
    Gateway(io::Result<usize>),
    GatewaySilent,
    ClientIdle,
}

struct Link<'a> {
    client: SplitStream<WebSocket>,
    outbox: Outbox,
    gateway: TcpStream,
    tunnel: &'a mut Tunnel,
    from_client: Decoder,
    from_gateway: Decoder,
    relay: Relay,
    timing: Timing,
    buffer: Vec<u8>,
    gateway_quiet: Quiet,
    client_quiet: Quiet,
    /// The client's own `disconnect` already went to guacd.
    told_gateway: bool,
    /// Kept for the tunnel's life only (GW-014).
    _connection_id: ConnectionId,
}

impl Link<'_> {
    /// The client's open instruction carries a new UUID, never guacd's connection ID (K4
    /// Section 4, GW-014).
    async fn run(&mut self, after_ready: Vec<Instruction>) -> End {
        let opened = tunnel_opened(&Uuid::now_v7().to_string());
        self.outbox.put(&opened);
        if let Some(end) = self.relay_gateway(after_ready).await {
            return end;
        }
        loop {
            let turn = self.next_turn().await;
            if let Some(end) = self.on_turn(turn).await {
                return end;
            }
        }
    }

    async fn next_turn(&mut self) -> Turn {
        let telling = self.outbox.is_sending();
        let hears = self.outbox.has_room();
        tokio::select! {
            signal = self.tunnel.ended() => Turn::Signalled(signal),
            message = self.client.next(), if hears => Turn::Client(message),
            told = self.outbox.send(), if telling => Turn::Told(told),
            read = self.gateway.read(&mut self.buffer), if !telling => Turn::Gateway(read),
            () = sleep_until(self.gateway_quiet.due()), if !telling => Turn::GatewaySilent,
            () = sleep_until(self.client_quiet.due()), if !telling => Turn::ClientIdle,
        }
    }

    /// Each wait restarts once the turn is handled, so time spent writing to the other side
    /// never counts as this side's silence.
    async fn on_turn(&mut self, turn: Turn) -> Option<End> {
        match turn {
            Turn::Signalled(signal) => Some(End::from(signal)),
            Turn::Client(message) => {
                let ended = self.on_client(message).await;
                self.client_quiet.restart(Instant::now());
                ended
            }
            Turn::Told(told) => {
                let now = Instant::now();
                self.client_quiet.restart(now);
                self.gateway_quiet.restart(now);
                told.err()
            }
            Turn::Gateway(read) => {
                let ended = self.on_gateway(read).await;
                self.gateway_quiet.restart(Instant::now());
                ended
            }
            Turn::GatewaySilent => {
                self.gateway_quiet.restart(Instant::now());
                let nop = Instruction::new("nop", Vec::<String>::new());
                self.outbox.put(&nop);
                None
            }
            Turn::ClientIdle => Some(Cause::Timeout.into()),
        }
    }

    /// GW-011.
    async fn on_client(&mut self, message: Option<Result<Message, axum::Error>>) -> Option<End> {
        let text = match message {
            Some(Ok(Message::Text(text))) => text,
            Some(Ok(Message::Binary(bytes))) => return self.on_viewer(&bytes).await,
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => return None,
            Some(Ok(Message::Close(_))) | None => return Some(Cause::OperatorClosed.into()),
            Some(Err(error)) => return Some(unreadable(error).into()),
        };
        let Ok(instructions) = self.from_client.feed(text.as_bytes()) else {
            return Some(Cause::InvalidInstruction.into());
        };
        for instruction in instructions {
            let ended = match self.relay.on_client(instruction) {
                ClientStep::Forward(instruction) => self.forward(&instruction).await.err(),
                ClientStep::Reply(instruction) => {
                    self.outbox.put(&instruction);
                    None
                }
                ClientStep::Report(report) => {
                    self.tunnel.hear_client(report);
                    None
                }
                ClientStep::Drop => None,
                ClientStep::End { forward, cause } => {
                    if let Some(instruction) = forward {
                        self.release_held().await;
                        self.told_gateway = self.forward(&instruction).await.is_ok();
                    }
                    Some(cause.into())
                }
            };
            if ended.is_some() {
                return ended;
            }
        }
        None
    }

    async fn on_viewer(&mut self, bytes: &[u8]) -> Option<End> {
        let Some(pieces) = self.relay.on_viewer(bytes) else {
            return Some(Cause::InvalidInstruction.into());
        };
        for piece in pieces {
            if let Err(end) = self.forward(&piece).await {
                return Some(end);
            }
        }
        None
    }

    async fn on_gateway(&mut self, read: io::Result<usize>) -> Option<End> {
        let count = match read {
            Ok(0) => return Some(Cause::RemoteClosed.into()),
            Ok(count) => count,
            Err(_) => return Some(End::explained(Cause::GatewayError, GATEWAY_LOST)),
        };
        match self.from_gateway.feed(&self.buffer[..count]) {
            Ok(instructions) => self.relay_gateway(instructions).await,
            Err(_) => Some(Cause::GatewayError.into()),
        }
    }

    async fn relay_gateway(&mut self, instructions: Vec<Instruction>) -> Option<End> {
        for instruction in instructions {
            match self.relay.on_gateway(instruction) {
                GatewayStep::Forward(instruction) => {
                    if let Some(lag) = gateway_lag(&instruction) {
                        self.tunnel.hear_gateway(lag);
                    }
                    self.outbox.put(&instruction);
                }
                GatewayStep::Picture(bytes) => self.outbox.put_picture(bytes),
                GatewayStep::Drop => {}
                GatewayStep::Refuse(ack) => {
                    if let Err(end) = self.forward(&ack).await {
                        return Some(end);
                    }
                }
                GatewayStep::End { send, cause } => {
                    // The cause stands even if the client is gone by now: it came first.
                    self.outbox.put(&send);
                    return Some(self.tell_the_rest().await.unwrap_or_else(|| cause.into()));
                }
            }
        }
        None
    }

    /// Sends what waits for the client before the session ends; an end signal that comes first is the end.
    async fn tell_the_rest(&mut self) -> Option<End> {
        tokio::select! {
            signal = self.tunnel.ended() => Some(End::from(signal)),
            _ = self.outbox.send() => None,
        }
    }

    /// The encoded copy may hold what the operator typed, so it is zeroed once written.
    async fn forward(&mut self, instruction: &Instruction) -> Result<(), End> {
        let wire = Zeroizing::new(encode(instruction));
        let wait = self.timing.client_idle;
        write_gateway(&mut self.gateway, wire.as_bytes(), self.tunnel, wait).await
    }

    /// The release of each key and button that is down goes before the client's `disconnect`
    /// (RA-061, K4 Section 5).
    async fn release_held(&mut self) {
        for release in self.relay.releases() {
            if self.forward(&release).await.is_err() {
                return;
            }
        }
    }

    async fn close(self, cause: Cause) {
        let Self {
            client,
            outbox,
            gateway,
            told_gateway,
            mut relay,
            ..
        } = self;
        // For any other end the releases go before the hub's own `disconnect` (RA-061).
        let releases: Zeroizing<String> =
            Zeroizing::new(relay.releases().iter().map(encode).collect());
        let gateway = async move {
            if !told_gateway {
                leave_gateway(gateway, releases.as_bytes()).await;
            }
        };
        let client = async move {
            if let Some(client) = outbox.whole(client) {
                close(client, None, cause).await;
            }
        };
        tokio::join!(gateway, client);
    }
}
