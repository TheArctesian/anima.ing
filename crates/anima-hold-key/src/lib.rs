//! A key that a person holds in any application to speak, and Esc to stop (VOC-001, VOC-020).

#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "macos")]
pub use native::{Held, accessibility_allowed, hold};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    OptionSpace,
    F5,
    /// Alone. It needs the Accessibility permission.
    RightCommand,
    /// Only while a request runs, so that other applications keep it.
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Down,
    Up,
    /// The person used the key as a part of a shortcut, so it was no request.
    Abandoned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HoldError {
    #[error("a different application uses this key")]
    Taken,
    #[error("macOS does not permit this key without the Accessibility permission")]
    NotAllowed,
}
