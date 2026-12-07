//! The live event boundary for an attached daemon.

use tokio::sync::mpsc;

use super::Shared;
use crate::threads::wire::{self, Event};

pub(super) struct Attached {
    pub(super) id: u64,
    sender: mpsc::UnboundedSender<String>,
    replay_started: bool,
}

impl Attached {
    pub(super) fn new(id: u64, sender: mpsc::UnboundedSender<String>) -> Self {
        Self {
            id,
            sender,
            replay_started: false,
        }
    }
}

impl Shared {
    /// Retain live thread output until Hello can replay it on the new connection.
    /// Command and remote protocol replies are usable independently of that replay.
    pub fn send(&self, event: &Event) {
        let replayed = matches!(
            event,
            Event::Lines { .. } | Event::Waiting { .. } | Event::Exited { .. }
        );
        if let Some(connection) = &self.connection
            && (!replayed || connection.replay_started)
        {
            let _ = connection.sender.send(wire::frame(event));
        }
    }

    /// Called under the holder lock before sending Hello and its retained events.
    pub(in crate::threads) fn start_replay(&mut self) {
        if let Some(connection) = &mut self.connection {
            connection.replay_started = true;
        }
    }
}
