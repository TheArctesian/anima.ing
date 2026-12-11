//! The reads of session content that wait for their node (THR-288, K8 Section 13.2): held in
//! memory only, in no table and no log, and bounded. The time is a parameter (CQ-021), so a test
//! decides when a node is up. The lock is never held across an `await`; a read that its caller
//! drops leaves the book at once, so a cancelled request or a hub that shuts down leaves nothing.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use daemon_core::wire::{MOST_SESSION_READS, SessionContent, SessionRead};
use tokio::{
    sync::{Notify, oneshot},
    time::Instant,
};
use uuid::Uuid;

use crate::ids::DeviceId;

/// How long after the start of its last poll a node still counts as up for reads.
const UP_AFTER_POLL: Duration = Duration::from_secs(35);
/// The most reads that wait at once, and the most of one node (K8 Section 13.2).
const MOST_WAITING: usize = 16;
const MOST_WAITING_OF_NODE: usize = 4;

/// The hub's one book of waiting reads; the daemon routes and the GraphQL read share a clone.
#[derive(Clone, Default)]
pub struct Reads(Arc<Mutex<Book>>);

#[derive(Default)]
struct Book {
    waiting: HashMap<Uuid, Waiting>,
    nodes: HashMap<DeviceId, Node>,
}

#[derive(Default)]
struct Node {
    polls: usize,
    polled_at: Option<Instant>,
    bell: Arc<Notify>,
}

struct Waiting {
    device: DeviceId,
    ask: SessionRead,
    after: Option<i64>,
    offered: bool,
    answer: Option<oneshot::Sender<Answer>>,
}

/// What a waiting read gets from its node.
pub(super) enum Answer {
    Content(SessionContent),
    /// The node's answer broke K8 Section 13.2; the hub dropped it.
    Broken,
}

/// Why a read could not start.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    NodeDown,
    Busy,
}

/// What became of content a node gave.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::fleet) enum Delivery {
    Taken,
    /// No read of this node waits for it: the hub dropped it.
    Unasked,
    /// It broke K8 Section 13.2: the hub dropped it and the read ends as unavailable.
    Broken,
}

/// A read that waits for its node; dropping it takes it out of the book.
pub(super) struct Pending {
    book: Reads,
    read: Uuid,
    pub(super) answer: oneshot::Receiver<Answer>,
}

/// A node's open request for reads; dropping it ends the poll.
pub(in crate::fleet) struct Poll {
    book: Reads,
    device: DeviceId,
    pub(in crate::fleet) bell: Arc<Notify>,
}

impl Reads {
    fn book(&self) -> MutexGuard<'_, Book> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a read of `ask` on `device`, whose entries come after `after`.
    pub(super) fn ask(
        &self,
        device: DeviceId,
        (ask, after): (SessionRead, Option<i64>),
        now: Instant,
    ) -> Result<Pending, Refusal> {
        let mut book = self.book();
        let up = book.nodes.get(&device).is_some_and(|node| node.up(now));
        if !up {
            return Err(Refusal::NodeDown);
        }
        let of_node = book
            .waiting
            .values()
            .filter(|one| one.device == device)
            .count();
        if book.waiting.len() >= MOST_WAITING || of_node >= MOST_WAITING_OF_NODE {
            return Err(Refusal::Busy);
        }
        let (send, answer) = oneshot::channel();
        let read = ask.read;
        book.waiting.insert(
            read,
            Waiting {
                device,
                ask,
                after,
                offered: false,
                answer: Some(send),
            },
        );
        if let Some(node) = book.nodes.get(&device) {
            node.bell.notify_one();
        }
        drop(book);
        Ok(Pending {
            book: self.clone(),
            read,
            answer,
        })
    }

    /// Opens the one poll of `device`; `None` while another is open (K8 Section 13.2).
    pub(in crate::fleet) fn poll(&self, device: DeviceId, now: Instant) -> Option<Poll> {
        let mut book = self.book();
        let node = book.nodes.entry(device).or_default();
        if node.polls > 0 {
            return None;
        }
        node.polls = 1;
        node.polled_at = Some(now);
        let bell = Arc::clone(&node.bell);
        drop(book);
        Some(Poll {
            book: self.clone(),
            device,
            bell,
        })
    }

    /// The reads of `device` not yet offered to it, now marked offered.
    pub(in crate::fleet) fn offer(&self, device: DeviceId) -> Vec<SessionRead> {
        let mut book = self.book();
        book.waiting
            .values_mut()
            .filter(|one| one.device == device && !one.offered)
            .take(MOST_SESSION_READS)
            .map(|one| {
                one.offered = true;
                one.ask.clone()
            })
            .collect()
    }

    /// Gives `content` from `device` to the read it names. The check runs outside the lock.
    pub(in crate::fleet) fn deliver(&self, device: DeviceId, content: SessionContent) -> Delivery {
        let after = {
            let book = self.book();
            match book.waiting.get(&content.read) {
                Some(one) if one.device == device && one.answer.is_some() => one.after,
                _ => return Delivery::Unasked,
            }
        };
        let fits = content.fits(after);
        let Some(send) = self
            .book()
            .waiting
            .get_mut(&content.read)
            .filter(|one| one.device == device)
            .and_then(|one| one.answer.take())
        else {
            return Delivery::Unasked;
        };
        if fits {
            // A read whose caller has gone drops the content with the channel.
            let _gone = send.send(Answer::Content(content));
            Delivery::Taken
        } else {
            let _gone = send.send(Answer::Broken);
            Delivery::Broken
        }
    }
}

impl Node {
    fn up(&self, now: Instant) -> bool {
        self.polls > 0
            || self
                .polled_at
                .is_some_and(|at| now.saturating_duration_since(at) <= UP_AFTER_POLL)
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.book.book().waiting.remove(&self.read);
    }
}

impl Drop for Poll {
    fn drop(&mut self) {
        if let Some(node) = self.book.book().nodes.get_mut(&self.device) {
            node.polls = 0;
        }
    }
}
