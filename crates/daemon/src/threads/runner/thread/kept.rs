//! The updates of a thread that the runner keeps for a client that starts to watch, with a
//! bound of count and of bytes (THR-045). Pure.

use agent_threads::control::{Change, Update};
use agent_threads::drive::DriveEvent;

use super::Open;

use super::{KEPT, KEPT_BYTES, Thread};

impl Thread {
    /// The updates the runner keeps, for a client that starts to watch.
    pub fn kept(&self) -> impl DoubleEndedIterator<Item = &Update> {
        self.kept.iter().map(|(update, _)| update)
    }

    /// The newest updates the runner keeps, at most `most` of them and `bytes` of them, oldest
    /// first: what a new watch of a client gets of this thread.
    pub fn kept_newest(&self, most: usize, bytes: usize) -> impl Iterator<Item = &Update> {
        let mut used = 0;
        let mut from = self.kept.len();
        for (at, (_, size)) in self.kept.iter().enumerate().rev() {
            if self.kept.len() - at > most || used + size > bytes {
                break;
            }
            used += size;
            from = at;
        }
        self.kept.range(from..).map(|(update, _)| update)
    }

    /// The newest updates the runner keeps with a number below `before`, at most `most` of
    /// them and `bytes` of them, oldest first (TH106): what a client reads back.
    pub fn kept_before(
        &self,
        before: u64,
        most: usize,
        bytes: usize,
    ) -> impl Iterator<Item = &Update> {
        let end = self.kept.partition_point(|(update, _)| update.seq < before);
        let mut used = 0;
        let mut from = end;
        for (at, (_, size)) in self.kept.range(..end).enumerate().rev() {
            // The newest one is given however big it is, so that a client can always read on.
            if end - at > most || (used + size > bytes && from != end) {
                break;
            }
            used += size;
            from = at;
        }
        self.kept.range(from..end).map(|(update, _)| update)
    }

    /// What a new watch must know of this thread however few updates it gets: its row and each
    /// request that waits, as new changes (THR-030).
    #[must_use]
    pub fn now_changes(&self) -> Vec<Change> {
        let mut changes = vec![Change::State {
            state: self.row.state,
            row: Box::new(self.row.clone()),
        }];
        changes.extend(self.open.iter().filter(|(_, open)| !open.answering).map(
            |(id, Open { request, .. })| Change::Asked {
                request: *id,
                detail: request.clone(),
            },
        ));
        changes
    }

    /// After a restart: the numbers go on from `at_least`, as the record does not hold each
    /// number that a client saw.
    pub fn number_from(&mut self, at_least: u64) {
        self.seq = self.seq.max(at_least);
    }

    /// Gives `change` the next number of the thread for one client only: it is not kept, so the
    /// other watches never see the number, and a client takes a gap in the numbers.
    pub fn number(&mut self, change: Change) -> Update {
        self.seq += 1;
        Update {
            thread: self.row.id,
            seq: self.seq,
            change,
        }
    }

    /// Gives `change` the next number of the thread and keeps it.
    pub fn note(&mut self, change: Change) -> Update {
        self.seq += 1;
        let update = Update {
            thread: self.row.id,
            seq: self.seq,
            change,
        };
        if let Some(turn) = diff_of(&update.change) {
            // A diff holds the whole turn so far, so it stands for each earlier diff of the turn.
            let mut gone = 0;
            self.kept.retain(|(kept, size)| {
                let earlier = diff_of(&kept.change) == Some(turn);
                gone += if earlier { *size } else { 0 };
                !earlier
            });
            self.kept_bytes -= gone;
        }
        self.keep(&update);
        update
    }

    // Disk history is for display and replay only. Never drive a state transition.
    pub(in crate::threads::runner) fn restore_message(
        &mut self,
        update: &Update,
        since: std::time::SystemTime,
    ) {
        self.restored = Some((since, update.seq));
        self.number_from(update.seq);
        self.keep(update);
    }

    pub(in crate::threads::runner) fn check_restored(
        &mut self,
        since: Option<std::time::SystemTime>,
    ) {
        let Some((epoch, through)) = self.restored else {
            return;
        };
        if Some(epoch) == since {
            return;
        }
        self.restored = None;
        while self.kept.front().is_some_and(|(u, _)| u.seq <= through) {
            if let Some((_, size)) = self.kept.pop_front() {
                self.kept_bytes -= size;
            }
        }
    }

    fn keep(&mut self, update: &Update) {
        let bytes = serde_json::to_vec(update).map_or(0, |json| json.len());
        self.kept.push_back((update.clone(), bytes));
        self.kept_bytes += bytes;
        while self.kept.len() > KEPT || self.kept_bytes > KEPT_BYTES {
            let Some((_, gone)) = self.kept.pop_front() else {
                break;
            };
            self.kept_bytes -= gone;
        }
    }
}

/// The turn of a diff of a turn (TH101), or `None` when `change` is not one or names no turn: a
/// diff with no turn stands for no other diff.
fn diff_of(change: &Change) -> Option<&str> {
    match change {
        Change::Said {
            event: DriveEvent::TurnDiff {
                turn: Some(turn), ..
            },
        } => Some(turn),
        _ => None,
    }
}
