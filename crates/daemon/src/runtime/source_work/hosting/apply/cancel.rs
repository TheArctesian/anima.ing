//! The cancel of an `application_apply` at the daemon (contract K10 Section 6.4.6, version 0.13,
//! HOST-070): the stop `cancel` of the hub ends the apply with no change until the program begins
//! the stop of the project; after that the daemon drops it. Each other stop, `operator` too, is
//! the stop of Section 7.
use daemon_core::wire::{StopReason, WorkType};

use super::End;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cancel {
    /// Not an `application_apply`: each stop is the stop of Section 7.
    Off,
    /// The daemon has not sent the start, so the program has started nothing.
    BeforeStart,
    /// Started, or about to start, for a program that knows no cancel, or for an item with no
    /// mark: a stop `cancel` is dropped, each other stop is the stop of Section 7.
    Plain,
    /// Started as `start_cancellable_v1`, and no cancel was asked.
    Open,
    /// The hub asked a cancel that the daemon has not sent yet.
    Asked,
    /// The daemon sent `cancel`; the program answers `cancelled` or `starting`.
    Sent,
    /// The program sent `starting`: it stops the project, and a cancel is refused.
    Starting,
}

impl Cancel {
    pub(super) fn new(kind: WorkType) -> Self {
        if kind == WorkType::ApplicationApply {
            Self::BeforeStart
        } else {
            Self::Off
        }
    }

    /// The daemon sent the start of the apply.
    pub(super) fn started(&mut self, cancellable: bool) {
        if *self == Self::BeforeStart {
            *self = if cancellable { Self::Open } else { Self::Plain };
        }
    }

    /// What the stop `reason` of the hub ends: none when the apply goes on.
    pub(super) fn on_stop(&mut self, reason: StopReason) -> Option<End> {
        match (*self, reason) {
            (Self::BeforeStart, StopReason::Cancel) => Some(End::Cancelled),
            (Self::Open, StopReason::Cancel) => {
                *self = Self::Asked;
                None
            }
            (Self::Plain | Self::Asked | Self::Sent | Self::Starting, StopReason::Cancel) => None,
            (_, reason) => Some(End::Stopped(reason)),
        }
    }

    pub(super) const fn asked(self) -> bool {
        matches!(self, Self::Asked)
    }

    /// True once, when the daemon must now send `cancel`.
    pub(super) fn take_asked(&mut self) -> bool {
        let asked = self.asked();
        if asked {
            *self = Self::Sent;
        }
        asked
    }

    /// The program sent `starting`; false when it may not (it did not start as cancellable).
    pub(super) fn starting(&mut self) -> bool {
        let cancellable = matches!(self, Self::Open | Self::Asked | Self::Sent);
        if cancellable {
            *self = Self::Starting;
        }
        cancellable
    }

    /// The program may answer `cancelled`: the daemon sent `cancel`.
    pub(super) const fn sent(self) -> bool {
        matches!(self, Self::Sent)
    }
}

#[cfg(test)]
mod tests {
    use daemon_core::wire::{StopReason, WorkType};

    use super::{Cancel, End};

    #[test]
    fn host_070_before_the_start_the_stop_cancel_is_a_cancel_and_operator_a_stop() {
        let mut cancel = Cancel::new(WorkType::ApplicationApply);
        assert!(matches!(
            cancel.on_stop(StopReason::Cancel),
            Some(End::Cancelled)
        ));
        let mut stop = Cancel::new(WorkType::ApplicationApply);
        assert!(matches!(
            stop.on_stop(StopReason::Operator),
            Some(End::Stopped(StopReason::Operator))
        ));
    }

    #[test]
    fn host_070_a_cancel_is_sent_once_and_dropped_after_starting() {
        let mut cancel = Cancel::new(WorkType::ApplicationApply);
        cancel.started(true);
        assert!(cancel.on_stop(StopReason::Cancel).is_none());
        assert!(cancel.take_asked());
        assert!(!cancel.take_asked());
        assert!(cancel.sent());
        assert!(cancel.starting());
        assert!(cancel.on_stop(StopReason::Cancel).is_none());
        assert!(matches!(
            cancel.on_stop(StopReason::Operator),
            Some(End::Stopped(StopReason::Operator))
        ));
    }

    #[test]
    fn host_070_a_plain_start_drops_a_cancel_and_keeps_the_stop_of_section_7() {
        let mut cancel = Cancel::new(WorkType::ApplicationApply);
        cancel.started(false);
        assert!(!cancel.starting());
        assert!(cancel.on_stop(StopReason::Cancel).is_none());
        assert!(!cancel.take_asked());
        assert!(matches!(
            cancel.on_stop(StopReason::Operator),
            Some(End::Stopped(StopReason::Operator))
        ));
    }
}
