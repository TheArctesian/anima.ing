//! Who does what in the broker: one thread takes each request in and answers a list at once, and the
//! other one does everything else, one request after the other.
//!
//! A restore point can need many seconds on a slow drive. A list then shows the folders as the last
//! whole change left them, and says for how long a later change is waiting or running. A change is in
//! each list from before its caller hears that it is done.
#[cfg(test)]
mod tests;

use super::{gave_up, receive, send};
use crate::{
    Error, Request, Result,
    answer::list,
    folders::{Facts, Folders},
    volumes::Volumes,
};
use serde_json::Value;
use std::{
    collections::VecDeque,
    io,
    os::unix::net::UnixStream,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{SyncSender, TrySendError, sync_channel},
    },
    thread,
    time::Instant,
};

/// So many callers wait for their turn. One more is told that the server is busy.
const TURNS: usize = 64;

/// What the thread that takes requests in needs for itself.
pub struct Door<O> {
    /// Opens the same drive once more.
    pub open: O,
    /// The only account that may ask.
    pub owner: u32,
}

/// Serve each caller until no more come.
///
/// # Errors
/// No caller can come in any more.
pub fn serve_all<V: Volumes, R: Volumes>(
    mut callers: impl Iterator<Item = io::Result<UnixStream>> + Send + 'static,
    door: Door<impl FnOnce() -> R + Send + 'static>,
    mut folders: Folders<V>,
    mut act: impl FnMut(&mut Folders<V>, Request, &UnixStream) -> Result<Value>,
) -> Result<()> {
    let desk = Arc::new(Desk::new(folders.facts()));
    let (queue, turns) = sync_channel(TURNS);
    let front = Arc::clone(&desk);
    let front = thread::spawn(move || -> Result<()> {
        let front = Closing(front);
        let volumes = (door.open)();
        for caller in callers.by_ref() {
            let caller = caller.inspect_err(|error| {
                eprintln!("anima-os-folders: no caller can come in: {error}");
            })?;
            let served = match receive(&caller, door.owner) {
                Ok(None) => Ok(()),
                Ok(Some(Ok(request))) => {
                    front.0.take_in(Turn { caller, request }, &volumes, &queue)
                }
                Ok(Some(Err(error))) => send(&caller, Err(error)),
                Err(error) => Err(error),
            };
            told(served);
        }
        Ok(())
    });
    for turn in turns {
        told(desk.work(turn, |request, caller| {
            let answer = act(&mut folders, request, caller);
            // Also after an error: the record can have changed before it.
            (answer, folders.facts())
        }));
    }
    let ended = front.join();
    ended.unwrap_or_else(|_| Err(io::Error::other("the thread of the callers ended").into()))
}

fn told(served: Result<()>) {
    if let Err(error) = served {
        eprintln!("anima-os-folders: a request ended early: {error}");
    }
}

/// Closes the desk when the thread that takes requests in ends, also when it panics.
struct Closing(Arc<Desk>);

impl Drop for Closing {
    fn drop(&mut self) {
        self.0.present().closed = true;
        eprintln!("anima-os-folders: the broker stops after the change that runs now");
    }
}

struct Turn {
    caller: UnixStream,
    request: Request,
}

struct Desk(Mutex<Present>);

struct Present {
    facts: Arc<Facts>,
    /// Since when each change waits or runs that is not in the facts, in the order of the queue.
    changes: VecDeque<Instant>,
    /// No new caller can come in. Who waits is told that the server is busy, so that the broker ends
    /// soon and systemd starts it again.
    closed: bool,
}

impl Desk {
    fn new(facts: Facts) -> Self {
        Self(Mutex::new(Present {
            facts: Arc::new(facts),
            changes: VecDeque::new(),
            closed: false,
        }))
    }

    /// Nothing that can fail runs under this lock, so what it holds is always whole.
    fn present(&self) -> MutexGuard<'_, Present> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take_in(&self, turn: Turn, volumes: &impl Volumes, queue: &SyncSender<Turn>) -> Result<()> {
        if turn.request == (Request::List {}) {
            return send(&turn.caller, Ok(self.list(volumes)));
        }
        let changes = !turn.request.only_reads();
        if changes {
            self.present().changes.push_back(Instant::now());
        }
        let Err(TrySendError::Full(turn) | TrySendError::Disconnected(turn)) = queue.try_send(turn)
        else {
            return Ok(());
        };
        if changes {
            self.present().changes.pop_back();
        }
        send(&turn.caller, Err(Error::Busy))
    }

    fn list(&self, volumes: &impl Volumes) -> Value {
        let (facts, change) = {
            let present = self.present();
            let oldest = present.changes.front().map(Instant::elapsed);
            (Arc::clone(&present.facts), oldest)
        };
        // The drive answers without the lock, so that no change waits for a list.
        list(&facts, volumes, change)
    }

    fn work(
        &self,
        turn: Turn,
        act: impl FnOnce(Request, &UnixStream) -> (Result<Value>, Facts),
    ) -> Result<()> {
        let Turn { caller, request } = turn;
        let changes = !request.only_reads();
        if self.present().closed {
            return send(&caller, Err(Error::Busy));
        }
        // The request can have waited here for minutes. Its caller told a person that it failed, and
        // something new can have the same name now.
        let left = gave_up(&caller).unwrap_or(true);
        let done = (!left).then(|| act(request, &caller));
        let mut present = self.present();
        if changes {
            present.changes.pop_front();
        }
        let Some((answer, facts)) = done else {
            return Ok(());
        };
        present.facts = Arc::new(facts);
        drop(present);
        send(&caller, answer)
    }
}
