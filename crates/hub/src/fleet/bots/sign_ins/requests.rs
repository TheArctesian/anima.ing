//! The book of the open requests for the copy of a sign-in (K8 Sections 14.3 and 14.5, TH205):
//! held in memory only, in no table and no log, and bounded: at most one request for each node
//! and [`MOST_OPEN`] in all. A request is single use and lives [`LIFE`]. The time is a parameter
//! (CQ-021), so a test decides when a request ends and when a node is up. The lock is never held
//! across an `await`; a request whose person stops waiting leaves the book at once, and
//! [`CopyRequests::close`] ends each one when the hub stops.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use daemon_core::wire::{SignInBytes, SignInCopy, SignInCopyState, SignInRequest, is_one_object};
use tokio::{
    sync::{Notify, oneshot},
    time::Instant,
};
use uuid::Uuid;

use super::super::model::Program;
use crate::ids::DeviceId;

#[cfg(test)]
mod tests;

/// How long a request lives after the hub made it (K8 Section 14.3).
pub const LIFE: Duration = Duration::from_secs(20);
/// How long after the start of its last long request a node still counts as up for copies.
const UP_AFTER_HOLD: Duration = Duration::from_secs(35);
/// The most requests open at once (K8 Section 14.3).
pub const MOST_OPEN: usize = 4;

/// The hub's one book of copy requests; the daemon routes and the mutation share a clone.
#[derive(Clone, Default)]
pub struct CopyRequests(Arc<Mutex<Book>>);

#[derive(Default)]
struct Book {
    open: HashMap<Uuid, Open>,
    nodes: HashMap<DeviceId, Node>,
    closed: bool,
}

#[derive(Default)]
struct Node {
    holding: bool,
    held_at: Option<Instant>,
    bell: Arc<Notify>,
}

struct Open {
    device: DeviceId,
    program: Program,
    made: Instant,
    offered: bool,
    answer: Option<oneshot::Sender<Answer>>,
}

/// What a waiting person gets from the node.
pub enum Answer {
    /// The bytes of the login file, wiped on drop.
    Sent(SignInBytes),
    /// The node gave no sign-in, and why (K8 Section 14.4).
    Declined(SignInCopyState),
    /// The node's answer broke K8 Section 14.5, or the hub stopped.
    Unavailable,
}

/// Why a request could not start: both are `UNAVAILABLE` to the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The node holds no long request, and held none in the last 35 seconds.
    NotUp,
    /// A request of this node is open, [`MOST_OPEN`] are open, or the hub stops.
    Busy,
}

/// What became of a copy that a node sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// The request took it.
    Taken,
    /// No live request of this node and program has this ID: the hub dropped the body.
    Unasked,
    /// It broke K8 Section 14.5: the hub dropped it and the request ended as unavailable.
    Broken,
}

/// A person's request that waits for its node; dropping it takes it out of the book.
pub struct Waiting {
    book: CopyRequests,
    request: Uuid,
    pub answer: oneshot::Receiver<Answer>,
}

/// A node's long request; dropping it ends the hold.
pub struct Hold {
    book: CopyRequests,
    device: DeviceId,
    pub bell: Arc<Notify>,
}

impl CopyRequests {
    fn book(&self) -> MutexGuard<'_, Book> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens the request `request` for the sign-in of `program` on `device`, made at `now`.
    ///
    /// # Errors
    /// [`Refusal`] when the node is not up for copies or the book is full.
    pub fn ask(
        &self,
        (device, program): (DeviceId, Program),
        request: Uuid,
        now: Instant,
    ) -> Result<Waiting, Refusal> {
        let mut book = self.book();
        if book.closed {
            return Err(Refusal::Busy);
        }
        if !book.nodes.get(&device).is_some_and(|node| node.up(now)) {
            return Err(Refusal::NotUp);
        }
        let of_node = book.open.values().any(|open| open.device == device);
        if of_node || book.open.len() >= MOST_OPEN || book.open.contains_key(&request) {
            return Err(Refusal::Busy);
        }
        let (send, answer) = oneshot::channel();
        let open = Open {
            device,
            program,
            made: now,
            offered: false,
            answer: Some(send),
        };
        book.open.insert(request, open);
        if let Some(node) = book.nodes.get(&device) {
            node.bell.notify_one();
        }
        drop(book);
        Ok(Waiting {
            book: self.clone(),
            request,
            answer,
        })
    }

    /// Opens the one long request of `device` at `now`; `None` while another is open or the hub
    /// stops (K8 Section 14.3).
    #[must_use]
    pub fn hold(&self, device: DeviceId, now: Instant) -> Option<Hold> {
        let mut book = self.book();
        if book.closed {
            return None;
        }
        let node = book.nodes.entry(device).or_default();
        if node.holding {
            return None;
        }
        node.holding = true;
        node.held_at = Some(now);
        let bell = Arc::clone(&node.bell);
        drop(book);
        Some(Hold {
            book: self.clone(),
            device,
            bell,
        })
    }

    /// The one live request of `device` that it was not given yet, now marked given.
    #[must_use]
    pub fn offer(&self, device: DeviceId, now: Instant) -> Option<SignInRequest> {
        let mut book = self.book();
        let (request, open) = book
            .open
            .iter_mut()
            .find(|(_, open)| open.device == device && !open.offered && open.live(now))?;
        open.offered = true;
        Some(SignInRequest {
            request: *request,
            program: open.program.as_str().to_owned(),
        })
    }

    /// Holds the long request of `device` for at most `longest` (K8 Section 14.3): `None`
    /// while another is open or the hub stops, else the request that came in that time, if one did.
    /// It takes the time of the clock; the lock is never held across the wait.
    pub async fn wait(&self, device: DeviceId, longest: Duration) -> Option<Option<SignInRequest>> {
        let hold = self.hold(device, Instant::now())?;
        let ringing = async {
            loop {
                if let Some(request) = self.offer(device, Instant::now()) {
                    return request;
                }
                // `notify_one` keeps a permit when no request waits, so a copy asked between the
                // offer and this wait still rings.
                hold.bell.notified().await;
            }
        };
        let request = tokio::time::timeout(longest, ringing).await.ok();
        drop(hold);
        Some(request)
    }

    /// Gives `copy` from `device` to the live request that it names, for its program. The checks
    /// of the body run outside the lock, before the search, so a broken body is
    /// [`Delivery::Broken`] whether or not a request matches: the answer tells nothing about a
    /// request. The request ends with the first copy that names it.
    #[must_use]
    pub fn deliver(&self, device: DeviceId, copy: &SignInCopy, now: Instant) -> Delivery {
        let answer = checked(copy);
        let broken = matches!(answer, Answer::Unavailable);
        let send = self.book().open.get_mut(&copy.request).and_then(|open| {
            let names =
                open.device == device && open.program.as_str() == copy.program && open.live(now);
            if names { open.answer.take() } else { None }
        });
        let taken = send.is_some();
        if let Some(send) = send {
            // A person who stopped waiting drops the answer with the channel; the bytes are wiped.
            let _gone = send.send(answer);
        }
        match (broken, taken) {
            (true, _) => Delivery::Broken,
            (false, true) => Delivery::Taken,
            (false, false) => Delivery::Unasked,
        }
    }

    /// Ends each open request as unavailable and takes no more: the hub stops.
    pub fn close(&self) {
        let mut book = self.book();
        book.closed = true;
        for open in book.open.values_mut() {
            if let Some(send) = open.answer.take() {
                let _gone = send.send(Answer::Unavailable);
            }
        }
    }
}

/// The answer that a copy gives: the decoded bytes of one JSON object with `sent`, the state with
/// any other state, and unavailable for a body that breaks K8 Section 14.5.
fn checked(copy: &SignInCopy) -> Answer {
    if !copy.fits() {
        return Answer::Unavailable;
    }
    match (copy.state, copy.sign_in.as_ref()) {
        (SignInCopyState::Sent, Some(text)) => text
            .decode()
            .filter(|bytes| is_one_object(bytes.expose()))
            .map_or(Answer::Unavailable, Answer::Sent),
        (SignInCopyState::Sent, None) => Answer::Unavailable,
        (state, _) => Answer::Declined(state),
    }
}

impl Open {
    fn live(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.made) <= LIFE
    }
}

impl Node {
    fn up(&self, now: Instant) -> bool {
        self.holding
            || self
                .held_at
                .is_some_and(|at| now.saturating_duration_since(at) <= UP_AFTER_HOLD)
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        self.book.book().open.remove(&self.request);
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(node) = self.book.book().nodes.get_mut(&self.device) {
            node.holding = false;
        }
    }
}
