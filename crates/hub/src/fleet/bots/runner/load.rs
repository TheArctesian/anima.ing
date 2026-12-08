//! The warning of a small hub (THR-290, K12 Section 9; task TH217): whether a bot on the hub needs
//! the confirmation `hubLoad` before its first run.
//!
//! A run on the hub runs in the runner, which has its own limits, beside the hub and its database
//! on the same host. The warning is true when the runner is not up, when it sent no figures, when
//! the memory of the runner for each slot is below the need of one run, or when the memory of the
//! host left beside the runner is below the need of the hub and its database. The rule is pure:
//! the figures come from the frame `ready` of the runner, and the need is a parameter
//! ([`Need::PLACEHOLDER`] until TH219 measures a run).

use anima_runner_channel::{
    admission::{self, Admission, Need},
    message::{Egress, Limits},
};

/// What the runner last reported of its size: its figures, if it sent any, and its slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reported<'ready> {
    pub limits: Option<&'ready Limits>,
    pub slots: u32,
}

/// Whether a bot on the hub needs `hubLoad`. `None` is a runner that is not up: no channel, or no
/// `ready` on it yet. The route out of the runner plays no part: the warning is about its size.
#[must_use]
pub fn warns(reported: Option<Reported<'_>>, need: Need) -> bool {
    let Some(reported) = reported else {
        return true;
    };
    admission::judge(Egress::Restricted, reported.limits, reported.slots, need)
        == Admission::TooSmall
}
