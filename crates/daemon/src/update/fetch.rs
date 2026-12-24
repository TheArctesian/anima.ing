//! The daemon's part of an update: from the `update` instruction of the hub's answer to the files
//! that the second unit checks (K8 Sections 8.2 and 8.3). It gets the record, then the file, from its
//! hub with its daemon token, at most 3 times each, and only stores the bytes in its own folder; the
//! second unit trusts neither (ROL-008, ROL-010). It checks the signature of the record first only so
//! that it does not fetch a file for a record that the second unit would refuse.
//!
//! A hub that answers `UNAVAILABLE` on an update route is busy (its turns for files are taken), and
//! the try did not fail: the fetch ends with no refusal and no try (ROL-032), and the next instruction
//! fetches again after the wait of K8 Section 7. A hub that stays busy for [`BUSY_LIMIT`] ends the
//! fetch as `fetch_failed` (U11 review of the hub, F1).

use std::path::Path;
use std::sync::Arc;

use daemon_core::wire::{BatchUpdate, DaemonToken, TryCause, TryResult, UpdateInstruction};
use release_record::{Target, Version};

use super::layout::{Installation, Layout, own_target, second_unit};
use super::ledger::Outcome;
use super::report;
use super::request::Request;
use super::verify;
use crate::hub::HubClient;
use crate::push::pacing::Backoff;

mod download;
use download::{Fetch, Fetched, keep_refusal};
use futures_util::FutureExt;

/// The tries of each of the two requests for one instruction (K8 Section 8.3).
const TRIES: u32 = 3;
/// How long a request waits for its result before the daemon may ask again, in seconds.
const ASKED_WAIT: i64 = 15 * 60;
/// How long a busy hub may keep the daemon waiting, from its first `UNAVAILABLE`, in seconds.
pub const BUSY_LIMIT: i64 = 30 * 60;
/// The place of each wait in the spread of K8 Section 7: the middle, as the waits of one fetch.
const SPREAD: f64 = 0.5;

/// A hub that answered an update route `UNAVAILABLE`, and when the daemon may fetch again.
#[derive(Clone, Copy, Debug)]
pub struct HubBusy {
    since: i64,
    until: i64,
    backoff: Backoff,
}

impl HubBusy {
    /// After one more busy answer at `now` (seconds): the next wait of K8 Section 7, or `None` when
    /// the hub has been busy for [`BUSY_LIMIT`]. Pure.
    #[must_use]
    pub fn after(previous: Option<Self>, now: i64) -> Option<Self> {
        let mut busy = previous.unwrap_or(Self {
            since: now,
            until: now,
            backoff: Backoff::default(),
        });
        if now - busy.since >= BUSY_LIMIT {
            return None;
        }
        let wait = busy.backoff.failed(SPREAD).as_millis().div_ceil(1000);
        busy.until = now.saturating_add(i64::try_from(wait).unwrap_or(i64::MAX));
        Some(busy)
    }

    /// Whether the daemon still waits at `now`.
    #[must_use]
    pub const fn waits(&self, now: i64) -> bool {
        now < self.until
    }
}

/// The facts of one instruction.
#[derive(Clone, Copy, Debug)]
pub struct Facts {
    pub own: Version,
    pub off: bool,
    pub busy: bool,
    /// The second unit runs a replacement (its `pending` mark exists), or a fetch runs.
    pub working: bool,
    /// The newest request of this process: its version and its time.
    pub asked: Option<(Version, i64)>,
    /// The result of the newest try.
    pub last: Option<Outcome>,
    /// Seconds since the Unix epoch.
    pub now: i64,
}

/// The request to make for `instruction`, or `None` when this machine does nothing now (K8
/// Section 8.2). Pure.
#[must_use]
pub fn decide(instruction: &UpdateInstruction, facts: Facts) -> Option<Request> {
    let version: Version = instruction.version.parse().ok()?;
    if version == facts.own || facts.off || facts.busy || facts.working {
        return None;
    }
    if let Some((asked, at)) = facts.asked
        && asked == version
        && facts.now - at < ASKED_WAIT
        && facts.last.is_none_or(|last| last.at < at)
    {
        return None;
    }
    let spent = facts.last.is_some_and(|last| {
        last.version == version
            && (last.result == TryResult::Refused || last.tries >= daemon_core::wire::MAX_TRIES)
    });
    if spent && !instruction.again {
        return None;
    }
    let id = u64::try_from(facts.now).unwrap_or(0).saturating_mul(1000);
    Some(Request {
        version,
        again: instruction.again,
        id,
    })
}

/// The update of this daemon, held by the pusher of a machine with the second unit.
pub struct Updates {
    layout: Layout,
    target: Target,
    own: Version,
    keys: verify::ReleaseKeys,
    fetching: Option<tokio::task::JoinHandle<Fetched>>,
    asked: Option<(Version, i64)>,
    busy: Option<HubBusy>,
    marked: bool,
}

impl Updates {
    /// The update of this daemon, or `None` when only a person replaces its program (ROL-044):
    /// no second unit, no release version or no release target.
    #[must_use]
    pub fn open(home: &Path) -> Option<Self> {
        let layout = Layout::system();
        let program = std::env::current_exe().and_then(std::fs::canonicalize).ok();
        let found = Installation {
            program: program.as_deref(),
            home,
        };
        second_unit(&layout, &found, Path::exists).then_some(())?;
        Some(Self {
            layout,
            target: own_target()?,
            own: super::own_version()?,
            keys: verify::ReleaseKeys::built_in()?,
            fetching: None,
            asked: None,
            busy: None,
            marked: false,
        })
    }

    /// The update of a daemon with its second unit below `root`, for a test.
    #[cfg(test)]
    pub(crate) fn below(root: &Path, own: Version, keys: verify::ReleaseKeys) -> Self {
        Self {
            layout: Layout::below(root),
            target: Target::LinuxX8664,
            own,
            keys,
            fetching: None,
            asked: None,
            busy: None,
            marked: false,
        }
    }

    /// Waits for the fetch that runs, for a test.
    #[cfg(test)]
    pub(crate) async fn fetched(&self) {
        while self
            .fetching
            .as_ref()
            .is_some_and(|task| !task.is_finished())
        {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }

    /// The `update` member of the next batch.
    #[must_use]
    pub fn member(&self) -> BatchUpdate {
        report::member(&self.layout, self.target, report::is_busy())
    }

    /// After the hub accepted a push: the mark of this daemon's check, once for each start.
    pub fn accepted(&mut self) {
        let invocation = std::env::var("INVOCATION_ID").unwrap_or_default();
        self.accepted_in(&invocation);
    }

    /// As [`Updates::accepted`], for the start `invocation` of the unit. A mark that did not write
    /// is written at the next accepted push, so a good version is not rolled back as `no_check`
    /// (U11 final pass, D5).
    pub(crate) fn accepted_in(&mut self, invocation: &str) {
        if self.marked {
            return;
        }
        match report::mark_checked(&self.layout, self.own, invocation) {
            Ok(()) => self.marked = true,
            Err(error) => crate::report::update_not_written("the mark of the check", error.kind()),
        }
    }

    /// Acts on the hub's instruction: starts the fetch of its record and file when this machine
    /// takes it now.
    pub fn follow(
        &mut self,
        instruction: &UpdateInstruction,
        hub: Arc<HubClient>,
        token: DaemonToken,
    ) {
        let now = chrono::Utc::now().timestamp();
        self.follow_at(instruction, (hub, token), now);
    }

    /// As [`Updates::follow`], at `now` (seconds since the Unix epoch).
    pub(crate) fn follow_at(
        &mut self,
        instruction: &UpdateInstruction,
        (hub, token): (Arc<HubClient>, DaemonToken),
        now: i64,
    ) {
        self.settle_fetch(now);
        if self.busy.is_some_and(|busy| busy.waits(now)) {
            return;
        }
        let fetching = self
            .fetching
            .as_ref()
            .is_some_and(|task| !task.is_finished());
        let last = report::newest_outcome(&self.layout);
        let facts = Facts {
            own: self.own,
            off: self.layout.off().exists(),
            busy: report::is_busy(),
            working: fetching || self.layout.pending().exists(),
            asked: self.asked,
            last,
            now,
        };
        let Some(request) = decide(instruction, facts) else {
            return;
        };
        self.asked = Some((request.version, now));
        let job = Fetch {
            hub,
            token,
            inbox: self.layout.inbox.clone(),
            target: self.target,
            keys: self.keys.clone(),
        };
        self.fetching = Some(tokio::spawn(job.run(request)));
    }

    /// Takes the end of a fetch that finished: a busy hub makes the next fetch wait, and ends as
    /// `fetch_failed` after [`BUSY_LIMIT`]; each other end clears the wait.
    fn settle_fetch(&mut self, now: i64) {
        let Some(Ok(fetched)) = self.fetching.as_mut().and_then(FutureExt::now_or_never) else {
            return;
        };
        self.fetching = None;
        let Fetched::Busy(version) = fetched else {
            self.busy = None;
            return;
        };
        self.asked = None;
        self.busy = HubBusy::after(self.busy, now);
        if self.busy.is_none() {
            keep_refusal(&self.layout.inbox, version, TryCause::FetchFailed);
        }
    }
}

impl Drop for Updates {
    fn drop(&mut self) {
        if let Some(task) = self.fetching.take() {
            task.abort();
        }
    }
}
