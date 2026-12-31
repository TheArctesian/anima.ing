//! When a voice model may load again by itself, by the rules of a pin.

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::returns::{
    Displaced, FIRST_INTERVAL, LONGEST_INTERVAL, QUIET_AFTER_BUSY,
};
use daemon_core::model_work::memory::room::Load;
use daemon_core::model_work::voice::published::Reason;
use uuid::Uuid;

/// When the next load by itself may start.
#[derive(Debug, Default)]
pub(super) struct Pace {
    /// The last load took its copy after a loss, and when.
    returned_at: Option<u64>,
    interval: u64,
    pub(super) not_before: u64,
    /// The reason that the voice program reads meanwhile.
    pub(super) waiting: Option<Reason>,
    pub(super) lost: bool,
}

impl Pace {
    pub(super) fn failed(&mut self, cause: Cause, now: u64) {
        let wait = if cause == Cause::MemoryBusy {
            QUIET_AFTER_BUSY
        } else {
            self.interval = self
                .interval
                .saturating_mul(2)
                .clamp(FIRST_INTERVAL, LONGEST_INTERVAL);
            self.interval
        };
        self.not_before = now.saturating_add(wait);
        self.waiting = Some(cause.into());
    }

    pub(super) fn loaded(&mut self, now: u64) {
        self.returned_at = self.lost.then_some(now);
        self.not_before = 0;
        self.waiting = None;
        self.lost = false;
    }

    /// A person asks for the model now, so the next load does not wait. The interval stays: if this load fails too, the
    /// daemon waits longer by itself.
    pub(super) fn asked(&mut self) {
        self.not_before = 0;
    }

    /// A different load took the memory, or the server ended: the copy comes back by the rules of a pin.
    pub(super) fn lost(&mut self, copy: Uuid, now: u64) {
        let last = self.returned_at.map(|at| (at, self.interval));
        let mark = Displaced::new(copy, Load { parts: Vec::new() }, last, now);
        self.interval = mark.interval;
        self.not_before = mark
            .returned_at
            .map_or(0, |at| at.saturating_add(mark.interval));
        self.waiting = (self.not_before > now).then_some(Reason::MemoryBusy);
        self.lost = true;
    }
}

#[cfg(test)]
mod tests;
