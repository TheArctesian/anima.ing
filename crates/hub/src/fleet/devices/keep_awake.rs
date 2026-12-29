//! Which computers stay awake (K1 `Device.keepAwake`, K8 Section 15): the mode that a person
//! chose, the default for a device with none, and what the daemon says that it does.

pub(super) mod store;
#[cfg(test)]
mod tests;

use daemon_core::wire::{KeepAwakeMode, KeepAwakeState};

pub(crate) use store::record;

/// The setting of one device; the default is a device that nothing was ever said about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepAwake {
    /// `None`: no person chose a mode.
    pub chosen: Option<KeepAwakeMode>,
    /// `None`: the daemon does not take the setting, or no batch came yet.
    pub state: Option<KeepAwakeState>,
    pub hosts_applications: bool,
}

impl KeepAwake {
    /// A computer that hosts applications stays awake while it has mains power, unless a person
    /// chose differently: an application must not stop because nobody uses the computer.
    #[must_use]
    pub const fn effective(self) -> KeepAwakeMode {
        match (self.chosen, self.hosts_applications) {
            (Some(mode), _) => mode,
            (None, true) => KeepAwakeMode::OnMains,
            (None, false) => KeepAwakeMode::Never,
        }
    }
}
