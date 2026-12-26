//! The messages that wait to go to the client.

use std::{collections::VecDeque, future::poll_fn, time::Duration};

use axum::extract::ws::{Message, Utf8Bytes, WebSocket};
use futures_util::{
    SinkExt as _,
    stream::{SplitSink, SplitStream},
};
use guac_protocol::{Instruction, encode};
use tokio::time::{Instant, timeout_at};

use crate::{Cause, Detail, End};

/// With more messages waiting than this, the client is not heard: a client that sends pings and reads
/// no answer cannot fill the memory of the hub.
const MOST_WAITING: usize = 256;

pub(super) struct Outbox {
    client: SplitSink<WebSocket, Message>,
    waiting: VecDeque<Message>,
    /// Messages wait, or the last of them is not yet flushed.
    sending: bool,
    /// When the client last took a message.
    taken: Instant,
    /// How long the client may take no message.
    wait: Duration,
}

impl Outbox {
    pub(super) fn new(client: SplitSink<WebSocket, Message>, wait: Duration) -> Self {
        Self {
            client,
            waiting: VecDeque::new(),
            sending: false,
            taken: Instant::now(),
            wait,
        }
    }

    pub(super) const fn is_sending(&self) -> bool {
        self.sending
    }

    pub(super) fn has_room(&self) -> bool {
        self.waiting.len() < MOST_WAITING
    }

    /// Characters outside the Basic Multilingual Plane go out as U+FFFD, so each length is the
    /// same in code points and UTF-16 units, and remote text such as a terminal title cannot end an element
    /// early in guacamole-common-js before 1.5.2 (K4 Section 4, R-046).
    pub(super) fn put(&mut self, instruction: &Instruction) {
        let text = Utf8Bytes::from(encode(&instruction.with_bmp_text()));
        self.push(Message::Text(text));
    }

    pub(super) fn put_picture(&mut self, bytes: Vec<u8>) {
        self.push(Message::Binary(bytes.into()));
    }

    fn push(&mut self, message: Message) {
        if !self.sending {
            self.sending = true;
            self.taken = Instant::now();
        }
        self.waiting.push_back(message);
    }

    /// Sends each message that waits. It can be dropped at any await and called again. A failed send is
    /// the client leaving; one that stalls past the wait is a timeout (K4 Section 4).
    pub(super) async fn send(&mut self) -> Result<(), End> {
        while !self.waiting.is_empty() {
            let ready = poll_fn(|context| self.client.poll_ready_unpin(context));
            taken(&timeout_at(self.taken + self.wait, ready).await)?;
            if let Some(message) = self.waiting.pop_front() {
                taken(&Ok(self.client.start_send_unpin(message)))?;
            }
            self.taken = Instant::now();
        }
        taken(&timeout_at(self.taken + self.wait, self.client.flush()).await)?;
        self.sending = false;
        Ok(())
    }

    /// The whole socket again, to close it; `None` when `client` is the half of a different socket.
    pub(super) fn whole(self, client: SplitStream<WebSocket>) -> Option<WebSocket> {
        self.client.reunite(client).ok()
    }
}

fn taken(sent: &Result<Result<(), axum::Error>, tokio::time::error::Elapsed>) -> Result<(), End> {
    match sent {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) => Err(Cause::OperatorClosed.into()),
        Err(_) => Err(End::detailed(Cause::Timeout, Detail::ClientStoppedReading)),
    }
}
