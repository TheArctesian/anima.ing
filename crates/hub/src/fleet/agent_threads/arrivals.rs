//! Wakes the followers of a thread when an entry of it is committed, so `agentThreadEntries` need not wait for its next
//! timed read (THR-023). It carries the thread only: the entries, their order and the place of each follower come from
//! the database, so a wake-up that is lost costs time and no entry.

use std::time::Duration;

use tokio::{
    sync::broadcast::{
        self, Receiver,
        error::{RecvError, TryRecvError},
    },
    time::{Instant, sleep_until, timeout_at},
};
use uuid::Uuid;

const CAPACITY: usize = 256;

/// The hub's one value of this kind: each writer of entries publishes on it and each follower listens to it.
#[derive(Clone, Debug)]
pub struct Arrivals {
    sender: broadcast::Sender<Uuid>,
}

impl Arrivals {
    /// Call it after the commit: a follower reads the database at once.
    pub(in crate::fleet) fn publish(&self, thread: Uuid) {
        // `send` fails only when nobody follows a thread: there is nobody to wake.
        let _ = self.sender.send(thread);
    }

    pub(in crate::fleet) fn follow(&self, thread: Uuid) -> Follower {
        Follower {
            thread,
            receiver: self.sender.subscribe(),
        }
    }
}

impl Default for Arrivals {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(CAPACITY);
        Self { sender }
    }
}

pub(in crate::fleet) struct Follower {
    thread: Uuid,
    receiver: Receiver<Uuid>,
}

impl Follower {
    /// Forgets the wake-ups up to now. Call it just before a read, which sees the entries that they announced.
    pub(super) fn catch_up(&mut self) {
        while !matches!(
            self.receiver.try_recv(),
            Err(TryRecvError::Empty | TryRecvError::Closed)
        ) {}
    }

    /// Returns when the thread may have a new entry, at the latest after `limit`.
    pub(in crate::fleet) async fn wait(&mut self, limit: Duration) {
        let end = Instant::now() + limit;
        loop {
            match timeout_at(end, self.receiver.recv()).await {
                Ok(Ok(thread)) if thread != self.thread => {}
                // A follower that lagged cannot know whether its thread was among those it missed.
                Ok(Ok(_) | Err(RecvError::Lagged(_))) | Err(_) => return,
                Ok(Err(RecvError::Closed)) => return sleep_until(end).await,
            }
        }
    }
}

#[cfg(test)]
mod tests;
