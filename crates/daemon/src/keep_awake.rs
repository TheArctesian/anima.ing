//! Keeps this computer awake as its device setting in the hub says (K8 Section 15), so that no
//! person runs a command for it and no desktop application must run. It holds idle sleep only:
//! it changes no sleep setting, needs no administrator, and the display can still sleep.

#[cfg(unix)]
mod hold;
#[cfg(unix)]
mod keeper;
#[cfg(all(test, unix))]
mod tests;

use daemon_core::wire::{BatchKeepAwake, KeepAwakeMode, KeepAwakeState};
use tokio::{sync::watch, task::JoinSet};

#[cfg(unix)]
pub use keeper::run;

/// Keeps this computer awake as the hub says; a container of a hosted hub and Windows cannot.
pub(crate) fn begin(tasks: &mut JoinSet<()>, exchange: Exchange, hosted: bool) {
    #[cfg(unix)]
    if !hosted {
        tasks.spawn(run(exchange));
        return;
    }
    exchange.report(KeepAwakeState::Unsupported);
    #[cfg(windows)]
    let _ = (tasks, exchange, hosted);
}

/// What the pusher and the task that holds the computer awake tell each other. The last mode
/// stays while the hub does not answer.
#[derive(Clone)]
pub struct Exchange {
    asked: watch::Sender<Option<KeepAwakeMode>>,
    state: watch::Sender<Option<KeepAwakeState>>,
}

impl Default for Exchange {
    /// It reports nothing, so the hub tells no mode, until a state is set.
    fn default() -> Self {
        Self {
            asked: watch::Sender::new(None),
            state: watch::Sender::new(None),
        }
    }
}

impl Exchange {
    /// The mode that the hub told; an answer without one keeps the mode.
    pub(crate) fn ask(&self, mode: Option<KeepAwakeMode>) {
        if let Some(mode) = mode {
            self.asked.send_if_modified(|asked| {
                let changed = *asked != Some(mode);
                *asked = Some(mode);
                changed
            });
        }
    }

    /// Each batch carries `state` from now on.
    pub fn report(&self, state: KeepAwakeState) {
        self.state.send_replace(Some(state));
    }

    pub(crate) fn member(&self) -> Option<BatchKeepAwake> {
        self.state.borrow().map(|state| BatchKeepAwake { state })
    }
}
