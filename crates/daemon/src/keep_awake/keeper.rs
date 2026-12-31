//! Follows the mode: it checks the power source and the hold, and says what it found.

use std::time::Duration;

use daemon_core::{
    hardware::power::Power,
    wire::{KeepAwakeMode, KeepAwakeState},
};

use super::{
    Exchange,
    hold::{Hold, Programs},
};
use crate::{readers, report};

/// The time between two checks of the power source and of the hold.
const CHECK_EVERY: Duration = Duration::from_secs(20);

/// Follows the mode of `exchange` and reports the state after each check, until it is
/// dropped; the hold ends with it.
pub async fn run(exchange: Exchange) {
    let mut keeper = Keeper::new(Programs::of_this_system());
    let mut asked = exchange.asked.subscribe();
    let mut last = KeepAwakeState::Off;
    exchange.report(last);
    loop {
        let mode = asked.borrow_and_update().unwrap_or(KeepAwakeMode::Never);
        let power = match mode {
            KeepAwakeMode::OnMains => readers::power().await,
            KeepAwakeMode::Never | KeepAwakeMode::Always => None,
        };
        let state = keeper.follow(mode, power).await;
        if state != last {
            match state {
                KeepAwakeState::Unavailable | KeepAwakeState::PowerUnknown => {
                    report::not_kept_awake(state);
                }
                _ => report::keep_awake(state),
            }
            last = state;
        }
        exchange.report(state);
        // `exchange` holds the sender, so a change never ends in an error here.
        let _ = tokio::time::timeout(CHECK_EVERY, asked.changed()).await;
    }
}

/// Why the computer may sleep now; `None` when it is to stay awake.
pub(super) const fn released(mode: KeepAwakeMode, power: Option<Power>) -> Option<KeepAwakeState> {
    match (mode, power) {
        (KeepAwakeMode::Never, _) => Some(KeepAwakeState::Off),
        (KeepAwakeMode::Always, _) | (KeepAwakeMode::OnMains, Some(Power::Mains)) => None,
        (KeepAwakeMode::OnMains, Some(Power::Battery { .. })) => Some(KeepAwakeState::OnBattery),
        (KeepAwakeMode::OnMains, None) => Some(KeepAwakeState::PowerUnknown),
    }
}

pub(super) struct Keeper {
    programs: Programs,
    hold: Option<Hold>,
}

impl Keeper {
    pub(super) const fn new(programs: Programs) -> Self {
        Self {
            programs,
            hold: None,
        }
    }

    /// Starts or ends the hold; one whose program ended starts again.
    pub(super) async fn follow(
        &mut self,
        mode: KeepAwakeMode,
        power: Option<Power>,
    ) -> KeepAwakeState {
        if let Some(why) = released(mode, power) {
            self.hold = None;
            return why;
        }
        if !self.hold.as_mut().is_some_and(Hold::alive) {
            self.hold = self.programs.hold(std::process::id()).await;
        }
        self.hold
            .as_ref()
            .map_or(KeepAwakeState::Unavailable, Hold::state)
    }

    #[cfg(test)]
    pub(super) fn process(&self) -> Option<u32> {
        self.hold.as_ref().and_then(Hold::process)
    }
}
