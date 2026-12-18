//! What the daemon says of its own update in each batch (the `update` member of K8 Section 8.1),
//! whether it is busy (ROL-028), and the mark of its own check (ROL-029).

use std::sync::atomic::{AtomicUsize, Ordering};

use daemon_core::wire::{BatchUpdate, Switch};
use release_record::{Target, Version};

use super::files;
use super::layout::{Layout, target_text};
use super::ledger::{self, INSTALLED_FILE, Installed, Outcome, RESULT_FILE};
use super::trial::{Mark, is_invocation};
use super::watch::MARK_FILE;

/// The daemon's own refusals (a record whose signature does not hold, a fetch that failed), in
/// its folder of the request; the second unit writes the others.
pub const REFUSED_FILE: &str = "refused.json";

static BUSY: AtomicUsize = AtomicUsize::new(0);

/// Held while this daemon runs a job, a build or a job of a runner: a busy machine does not start
/// an update (ROL-028). Dropped, the machine is free again.
#[must_use = "the machine is busy only while the guard lives"]
pub struct Busy(());

impl Busy {
    pub fn hold() -> Self {
        BUSY.fetch_add(1, Ordering::SeqCst);
        Self(())
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Whether a [`Busy`] is held.
#[must_use]
pub fn is_busy() -> bool {
    BUSY.load(Ordering::SeqCst) > 0
}

/// The installed version and the previous one, as the second unit wrote them.
#[must_use]
pub fn installed(layout: &Layout) -> Option<Installed> {
    files::read_own(&layout.own.join(INSTALLED_FILE))
}

/// The newest result of a try: the second unit's or the daemon's own refusal.
#[must_use]
pub fn newest_outcome(layout: &Layout) -> Option<Outcome> {
    ledger::newest(
        files::read_own(&layout.own.join(RESULT_FILE)),
        files::read_own(&layout.inbox.join(REFUSED_FILE)),
    )
}

/// The `update` member of a batch of this machine.
#[must_use]
pub fn member(layout: &Layout, target: Target, busy: bool) -> BatchUpdate {
    BatchUpdate {
        target: target_text(target).to_owned(),
        switch: if layout.off().exists() {
            Switch::Off
        } else {
            Switch::On
        },
        previous: installed(layout)
            .and_then(|installed| installed.previous)
            .map(|version| version.to_string()),
        busy,
        last: newest_outcome(layout).map(|outcome| outcome.last()),
    }
}

/// Writes the mark of this daemon's own check: it started, and the hub accepted one push from it
/// (ROL-029). The second unit keeps the new version only for a mark of that version and of the
/// start that systemd sees (`INVOCATION_ID`). `anima-daemon doctor` (MET-023) is not built, so the
/// mark does not wait for it yet.
///
/// # Errors
///
/// The error of the write.
pub fn mark_checked(layout: &Layout, version: Version, invocation: &str) -> std::io::Result<()> {
    if !is_invocation(invocation) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    std::fs::create_dir_all(&layout.check)?;
    let mark = Mark {
        version,
        invocation: invocation.to_owned(),
    };
    files::durable(&layout.check.join(MARK_FILE), mark.text().as_bytes(), 0o600)
}
