//! The terminal up to a running shell (K4 Sections 8.4 and 8.5). The tunnel sets only the PTY
//! size: the terminal type and the environment are the hub's (GW-013), and a command comes
//! only from the ticket (K4 Section 8.8).

use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use russh::ChannelMsg;
use tokio::time::{Instant, sleep_until, timeout_at};

use super::{
    control::{self, Control, Size},
    ending::{NO_ANSWER, NO_SIZE, PTY_REFUSED, SHELL_REFUSED, ended},
    link::Link,
    opening::SignedIn,
    route::Timing,
    writes::{close_client, leave_device},
};
use crate::fleet::sessions::{
    Tunnel,
    end::{Cause, End, unreadable},
    quiet::Quiet,
};

/// The terminal type the hub asks the device for (K4 Section 8.4).
const TERM: &str = "xterm-256color";

pub(super) async fn run(
    client: WebSocket,
    signed_in: SignedIn,
    tunnel: &mut Tunnel,
    timing: Timing,
) -> End {
    let SignedIn {
        mut handle,
        channel,
        command,
    } = signed_in;
    let (reader, writer) = channel.split();
    let now = Instant::now();
    let mut link = Link {
        client,
        reader,
        writer: Arc::new(writer),
        tunnel,
        timing,
        runs_command: command.is_some(),
        hub_quiet: Quiet::new(timing.hub_silence, now),
        client_quiet: Quiet::new(timing.client_idle, now),
        writing: None,
        write_due: now,
    };
    let started = match &command {
        Some(command) => link.start_command(command).await,
        None => link.start().await,
    };
    let end = match started {
        Ok(()) => link.relay(&mut handle).await,
        Err(end) => end,
    };
    let Link {
        client,
        writer,
        writing,
        ..
    } = link;
    drop(writing);
    tokio::join!(
        close_client(client, end.cause),
        leave_device(handle, &writer)
    );
    end
}

impl Link<'_> {
    async fn start(&mut self) -> Result<(), End> {
        let size = self.first_size().await?;
        let (cols, rows) = (u32::from(size.cols), u32::from(size.rows));
        let writer = Arc::clone(&self.writer);
        let pty = async move { writer.request_pty(true, TERM, cols, rows, 0, 0, &[]).await };
        let due = Instant::now() + self.timing.request;
        handed(self.tunnel, pty, due).await?;
        self.replied(PTY_REFUSED, due).await?;
        let writer = Arc::clone(&self.writer);
        let shell = async move { writer.request_shell(true).await };
        let due = Instant::now() + self.timing.request;
        handed(self.tunnel, shell, due).await?;
        self.replied(SHELL_REFUSED, due).await
    }

    /// The client's first message must be `resize` (K4 Section 8.4).
    async fn first_size(&mut self) -> Result<Size, End> {
        let due = Instant::now() + self.timing.first_size;
        loop {
            tokio::select! {
                signal = self.tunnel.ended() => return Err(End::from(signal)),
                message = self.client.recv() => match message {
                    Some(Ok(Message::Text(text))) => return first(&text),
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    Some(Ok(Message::Binary(_))) => return Err(ended(Cause::InvalidInstruction)),
                    Some(Ok(Message::Close(_))) | None => return Err(ended(Cause::OperatorClosed)),
                    Some(Err(error)) => return Err(ended(unreadable(error))),
                },
                () = sleep_until(self.hub_quiet.due()) => self.ping().await?,
                () = sleep_until(due) => return Err(End::explained(Cause::Timeout, NO_SIZE)),
            }
        }
    }

    pub(super) async fn replied(&mut self, refused: &'static str, due: Instant) -> Result<(), End> {
        loop {
            let message = tokio::select! {
                signal = self.tunnel.ended() => return Err(End::from(signal)),
                message = timeout_at(due, self.reader.wait()) => message.ok(),
                () = sleep_until(self.hub_quiet.due()) => {
                    self.ping().await?;
                    continue;
                }
            };
            match message {
                Some(Some(ChannelMsg::Success)) => return Ok(()),
                Some(Some(ChannelMsg::Failure)) => {
                    return Err(End::explained(Cause::GatewayError, refused));
                }
                None => return Err(End::explained(Cause::GatewayError, NO_ANSWER)),
                Some(Some(ChannelMsg::Close)) => return Err(ended(Cause::RemoteClosed)),
                Some(None) => return Err(ended(Cause::GatewayError)),
                Some(Some(message)) => self.output(message).await?,
            }
        }
    }
}

/// No ping during the hand-off (K4 Section 8.4): russh's queue waits only when the connection's
/// task stopped, and the request wait ends that.
pub(super) async fn handed(
    tunnel: &mut Tunnel,
    request: impl Future<Output = Result<(), russh::Error>>,
    due: Instant,
) -> Result<(), End> {
    tokio::select! {
        signal = tunnel.ended() => Err(End::from(signal)),
        handed = timeout_at(due, request) => match handed {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(ended(Cause::GatewayError)),
            Err(_) => Err(End::explained(Cause::GatewayError, NO_ANSWER)),
        },
    }
}

fn first(text: &str) -> Result<Size, End> {
    match control::parse(text) {
        Ok(Control::Resize(size)) => Ok(size),
        Ok(Control::Ping | Control::Eof) | Err(_) => Err(ended(Cause::InvalidInstruction)),
    }
}
