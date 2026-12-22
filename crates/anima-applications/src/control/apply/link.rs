//! The daemon of one apply: whether it is there, whether it may still ask, and its cancel
//! (contract K10 Section 6.4.6, HOST-070). Before `starting` a cancel ends the apply with no
//! change; after it the program drops a cancel.
use std::{cell::Cell, os::unix::net::UnixStream};

use anima_applications_wire::Reply;

use crate::execution::Fault;

use super::super::wire::{self, Peer};

pub(super) struct Link<'a> {
    stream: &'a UnixStream,
    authorized: &'a dyn Fn() -> bool,
    /// The daemon sent `start_cancellable_v1`: it reads `starting` and may send `cancel`.
    cancellable: bool,
    asked: Cell<bool>,
    started: Cell<bool>,
}

impl<'a> Link<'a> {
    pub(super) fn new(
        stream: &'a UnixStream,
        authorized: &'a dyn Fn() -> bool,
        cancellable: bool,
    ) -> Self {
        Self {
            stream,
            authorized,
            cancellable,
            asked: Cell::new(false),
            started: Cell::new(false),
        }
    }

    /// Before a step: the pair is still authorized, the daemon is there, and it asked no cancel.
    ///
    /// # Errors
    /// `command_failed` when the apply must start no later step.
    pub(super) fn permitted(&self) -> Result<(), Fault> {
        if (self.authorized)() && !self.cancel_asked() && self.peer() == Peer::Open {
            Ok(())
        } else {
            Err(Fault::CommandFailed)
        }
    }

    /// The last check directly before the command `up`, then `starting`: from here a cancel is
    /// refused (version 0.13).
    ///
    /// # Errors
    /// As [`Self::permitted`], and a fault of the socket while it sends `starting`.
    pub(super) fn starting(&self) -> Result<(), Fault> {
        self.permitted()?;
        if self.cancellable && !self.started.get() {
            wire::send(self.stream, &Reply::Starting).map_err(|_| Fault::CommandFailed)?;
            self.started.set(true);
        }
        Ok(())
    }

    /// True once the daemon asked a cancel before `starting`; the pull that runs then ends.
    pub(super) fn cancel_asked(&self) -> bool {
        if self.cancellable && !self.started.get() && !self.asked.get() {
            self.peer();
        }
        self.asked.get()
    }

    /// The apply ends `cancelled`: a cancel came before `starting`.
    pub(super) fn cancelled(&self) -> bool {
        self.asked.get() && !self.started.get()
    }

    /// The daemon now. After `starting`, a cancel is read and dropped.
    fn peer(&self) -> Peer {
        match wire::peer(self.stream) {
            Peer::Cancelled if self.cancellable && !self.started.get() => {
                self.asked.set(true);
                Peer::Cancelled
            }
            Peer::Cancelled if self.started.get() => Peer::Open,
            Peer::Cancelled | Peer::Closed => Peer::Closed,
            Peer::Open => Peer::Open,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read as _, Write as _},
        os::unix::net::UnixStream,
    };

    use anima_applications_wire::{Decision, Reply};

    use super::Link;

    fn send(daemon: &mut UnixStream, decision: Decision) {
        let body = serde_json::to_vec(&decision).expect("JSON");
        let length = u32::try_from(body.len()).expect("a short frame");
        daemon.write_all(&length.to_be_bytes()).expect("written");
        daemon.write_all(&body).expect("written");
    }

    fn reply(daemon: &mut UnixStream) -> Reply {
        let mut length = [0; 4];
        daemon.read_exact(&mut length).expect("a length");
        let mut body = vec![0; u32::from_be_bytes(length) as usize];
        daemon.read_exact(&mut body).expect("a body");
        serde_json::from_slice(&body).expect("a reply")
    }

    #[test]
    fn host_070_a_cancel_before_starting_ends_the_apply_with_no_later_step() {
        let (program, mut daemon) = UnixStream::pair().expect("a pair");
        let authorized = || true;
        let link = Link::new(&program, &authorized, true);
        assert!(link.permitted().is_ok());
        send(&mut daemon, Decision::Cancel);
        assert!(link.cancel_asked());
        assert!(link.permitted().is_err());
        assert!(link.starting().is_err());
        assert!(link.cancelled());
    }

    #[test]
    fn host_070_after_starting_a_cancel_is_dropped_and_the_apply_goes_on() {
        let (program, mut daemon) = UnixStream::pair().expect("a pair");
        let authorized = || true;
        let link = Link::new(&program, &authorized, true);
        assert!(link.starting().is_ok());
        assert!(matches!(reply(&mut daemon), Reply::Starting));
        send(&mut daemon, Decision::Cancel);
        assert!(link.permitted().is_ok());
        assert!(!link.cancel_asked());
        assert!(!link.cancelled());
        drop(daemon);
        assert!(link.permitted().is_err());
    }

    #[test]
    fn host_070_a_daemon_that_did_not_ask_for_a_cancel_gets_no_starting() {
        let (program, mut daemon) = UnixStream::pair().expect("a pair");
        let authorized = || true;
        let link = Link::new(&program, &authorized, false);
        assert!(link.starting().is_ok());
        send(&mut daemon, Decision::Cancel);
        // A frame from an older daemon is not a cancel: the apply stops as for a closed socket.
        assert!(link.permitted().is_err());
        assert!(!link.cancelled());
        drop(program);
        let mut rest = Vec::new();
        daemon.read_to_end(&mut rest).expect("the end");
        assert_eq!(rest.len(), 0, "no `starting` for an older daemon");
    }
}
