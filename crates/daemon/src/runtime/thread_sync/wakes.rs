//! When the publication of the thread rows runs (TH20). On Linux the runner says each change of
//! a row on one standing watch, and the files of the sharing settings say their change through
//! inotify, so the cycle runs when something changed and not on a clock. A slow backstop covers
//! what says nothing: a thread that the runner removed, an upload that the hub refused, the retry
//! of a recovery. Elsewhere nothing says a change yet, and the cycle runs each 5 s as before.

#[cfg(target_os = "linux")]
mod runner_watch;
#[cfg(target_os = "linux")]
mod sharing_files;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use crate::config::home::Home;

/// The pace of the cycle: never two cycles closer than `spacing`, and never longer apart than
/// `backstop`, also when nothing says a change.
#[derive(Clone, Copy)]
pub(super) struct Pace {
    pub(super) spacing: Duration,
    pub(super) backstop: Duration,
}

#[cfg(target_os = "linux")]
const PACE: Pace = Pace {
    spacing: Duration::from_secs(5),
    backstop: Duration::from_mins(1),
};
#[cfg(not(target_os = "linux"))]
const PACE: Pace = Pace {
    spacing: Duration::from_secs(5),
    backstop: Duration::from_secs(5),
};

/// A publication request of a remote launch waits for its summary. The runner records it in a
/// different task of this process, so the request rings here.
static PUBLICATION: Notify = Notify::const_new();

/// Says that a publication request was recorded, so that the next cycle offers its summary.
pub(crate) fn publication_requested() {
    PUBLICATION.notify_one();
}

pub(super) struct Wakes {
    pace: Pace,
    changed: Arc<Notify>,
    last: Option<Instant>,
    /// The tasks that ring `changed`; they end with the publication that they wake.
    sources: JoinSet<()>,
}

/// The wakes of the publication of `home`, with the sources of this platform.
pub(super) fn start(home: &Home) -> Wakes {
    let mut wakes = Wakes::new(PACE);
    follow(home, &wakes.changed, &mut wakes.sources);
    wakes
}

#[cfg(target_os = "linux")]
fn follow(home: &Home, changed: &Arc<Notify>, sources: &mut JoinSet<()>) {
    sources.spawn(runner_watch::follow(home.clone(), changed.clone()));
    if !sharing_files::follow(home, Arc::downgrade(changed)) {
        tracing::warn!(
            "the sharing settings are read only once a minute: inotify is not available"
        );
    }
}

#[cfg(not(target_os = "linux"))]
fn follow(_: &Home, _: &Arc<Notify>, _: &mut JoinSet<()>) {}

impl Wakes {
    fn new(pace: Pace) -> Self {
        Self {
            pace,
            changed: Arc::new(Notify::new()),
            last: None,
            sources: JoinSet::new(),
        }
    }

    /// Waits until the next cycle may run: at once the first time, then after a change or the
    /// backstop, and never before the spacing since the last cycle began. When a source of the
    /// changes ends, the backstop becomes the spacing.
    pub(super) async fn next(&mut self) {
        if let Some(last) = self.last {
            tokio::select! {
                () = self.changed.notified() => {}
                () = PUBLICATION.notified() => {}
                Some(_) = self.sources.join_next(), if !self.sources.is_empty() => {
                    // A source that ended says no more changes: the cycle runs on its spacing.
                    self.pace.backstop = self.pace.spacing;
                }
                () = sleep_until(last + self.pace.backstop) => {}
            }
            sleep_until(last + self.pace.spacing).await;
        }
        self.last = Some(Instant::now());
    }
}
