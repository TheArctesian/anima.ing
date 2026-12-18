//! Daemon-side K10 delivery state for hub-launched agent threads (TH32 and TH33).
//!
//! The holder owns this store and must serialize its calls with local process and request changes.

#[cfg(unix)]
pub mod broker;
pub mod claim;
pub mod command;
#[cfg(unix)]
pub mod delivery;
#[cfg(unix)]
mod journal;
#[cfg(unix)]
pub mod launch;
pub mod policy;
pub mod start_here;
#[cfg(unix)]
mod time;
pub mod wire;

#[cfg(unix)]
pub use journal::{Store, StoreError};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{installed, personal, run};

/// Windows receives only direct children of a virtual private root. Never pass
/// a network-supplied drive, path separator, device name or stream to Win32.
#[cfg(any(windows, test))]
fn child_name(path: &str) -> Option<&str> {
    let name = path.strip_prefix("/Anima-Workspaces/")?;
    let stem = name.split('.').next()?.trim_end().to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix)
            .is_some_and(|n| n.len() == 1 && n.bytes().all(|b| b.is_ascii_digit()))
    });
    (!reserved
        && !stem.is_empty()
        && name.len() <= 128
        && !name.ends_with([' ', '.'])
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" ._-".contains(&b)))
    .then_some(name)
}

#[test]
fn windows_workspace_paths_are_single_safe_components() {
    assert_eq!(
        child_name("/Anima-Workspaces/Hello project-2"),
        Some("Hello project-2")
    );
    for part in [
        "..", "x/y", "C:other", r"a\b", "cOm1.txt", "nul .md", "LPT2", "a.", "x ", "", "x:stream",
        "COM¹",
    ] {
        assert!(child_name(&format!("/Anima-Workspaces/{part}")).is_none());
    }
}
