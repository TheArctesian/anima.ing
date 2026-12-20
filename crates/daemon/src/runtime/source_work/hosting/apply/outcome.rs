//! Convert the settled local outcome into an ordinary receipt and optional proof.

use anima_applications_wire::configuration::Projection;
use daemon_core::wire::{Held, StopReason, WorkReport, WorkState};

use super::{End, reports};

impl End {
    pub(super) fn configuration(&mut self) -> Option<Projection> {
        match self {
            Self::Configured(_, value) | Self::WentBackConfigured(_, _, value) => value.take(),
            _ => None,
        }
    }

    pub(super) fn report(self, held: Held, seconds: u64) -> Option<WorkReport> {
        match self {
            Self::Lost => None,
            Self::Refused(cause) => Some(reports::terminal(
                held,
                WorkState::Refused,
                Some(cause),
                seconds,
            )),
            Self::Failed(cause) => Some(reports::terminal(
                held,
                WorkState::Failed,
                Some(cause),
                seconds,
            )),
            Self::Applied(health) | Self::Configured(health, _) => {
                Some(reports::applied(held, &health, seconds))
            }
            Self::WentBack(health, data_not_restored)
            | Self::WentBackConfigured(health, data_not_restored, _) => Some(reports::went_back(
                held,
                (&health, data_not_restored),
                seconds,
            )),
            Self::Stopped(reason) => Some(reports::stopped(held, reason, seconds)),
            Self::Cancelled => Some(reports::terminal(
                held,
                WorkState::Stopped,
                Some("cancelled"),
                seconds,
            )),
            Self::Expired => Some(reports::stopped(held, StopReason::Expired, seconds)),
        }
    }
}
