//! A session that runs one command (K4 Section 8.8): no terminal, so the two outputs stay apart
//! and the exit status reaches the client.

use std::sync::Arc;

use axum::extract::ws::{Message, Utf8Bytes};
use russh::ChannelMsg;
use tokio::time::Instant;

use super::{control, ending::COMMAND_REFUSED, link::Link, shell::handed};
use crate::fleet::sessions::{Command, end::End};

/// The first byte of each binary message to the client.
const STDOUT: u8 = 1;
const STDERR: u8 = 2;

impl Link<'_> {
    pub(super) async fn start_command(&mut self, command: &Command) -> Result<(), End> {
        let writer = Arc::clone(&self.writer);
        let exec = async move { writer.exec(true, command.text()).await };
        let due = Instant::now() + self.timing.request;
        handed(self.tunnel, exec, due).await?;
        self.replied(COMMAND_REFUSED, due).await
    }

    pub(super) async fn command_output(&mut self, message: ChannelMsg) -> Result<(), End> {
        match message {
            ChannelMsg::Data { data } => self.send(marked(STDOUT, &data)).await,
            ChannelMsg::ExtendedData { data, ext: 1 } => self.send(marked(STDERR, &data)).await,
            ChannelMsg::ExitStatus { exit_status } => {
                let exit = Utf8Bytes::from(control::exit(exit_status));
                self.send(Message::Text(exit)).await
            }
            _ => Ok(()),
        }
    }
}

fn marked(stream: u8, bytes: &[u8]) -> Message {
    let mut frame = Vec::with_capacity(bytes.len() + 1);
    frame.push(stream);
    frame.extend_from_slice(bytes);
    Message::Binary(frame.into())
}
