//! The daemon's part of an update: from the `update` instruction of the hub's answer to the files
//! that the second unit checks (K8 Sections 8.2 and 8.3). It gets the record, then the file, from its
//! hub with its daemon token, at most 3 times each, and only stores the bytes in its own folder; the
//! second unit trusts neither (ROL-008, ROL-010). It checks the signature of the record first only so
//! that it does not fetch a file for a record that the second unit would refuse.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use daemon_core::wire::{
    BatchUpdate, DaemonToken, RefusalCode, TryCause, TryResult, UpdateInstruction, UpdateRequest,
};
use release_record::{Expected, FileCheck, Program, Target, Version};

use super::files;
use super::layout::{Installation, Layout, own_target, second_unit, target_text};
use super::ledger::Outcome;
use super::report::{self, REFUSED_FILE};
use super::request::Request;
use super::unit::{RECORD_FILE, REQUEST_FILE, SIGNATURE_FILE, STAGED_FILE};
use super::verify;
use crate::hub::HubClient;
use crate::hub::answer::Answer;
use crate::push::pacing::Backoff;

/// The tries of each of the two requests for one instruction (K8 Section 8.3).
const TRIES: u32 = 3;
/// How long a request waits for its result before the daemon may ask again, in seconds.
const ASKED_WAIT: i64 = 15 * 60;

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
    fetching: Option<tokio::task::JoinHandle<()>>,
    asked: Option<(Version, i64)>,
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
            fetching: None,
            asked: None,
            marked: false,
        })
    }

    /// The update of a daemon with its second unit below `root`, for a test.
    #[cfg(test)]
    pub(crate) fn below(root: &Path, own: Version) -> Self {
        Self {
            layout: Layout::below(root),
            target: Target::LinuxX8664,
            own,
            fetching: None,
            asked: None,
            marked: false,
        }
    }

    /// The `update` member of the next batch.
    #[must_use]
    pub fn member(&self) -> BatchUpdate {
        report::member(&self.layout, self.target, report::is_busy())
    }

    /// After the hub accepted a push: the mark of this daemon's check, once for each start.
    pub fn accepted(&mut self) {
        if self.marked {
            return;
        }
        self.marked = true;
        let invocation = std::env::var("INVOCATION_ID").unwrap_or_default();
        if let Err(error) = report::mark_checked(&self.layout, self.own, &invocation) {
            crate::report::update_not_written("the mark of the check", error.kind());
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
        };
        self.fetching = Some(tokio::spawn(job.run(request)));
    }
}

impl Drop for Updates {
    fn drop(&mut self) {
        if let Some(task) = self.fetching.take() {
            task.abort();
        }
    }
}

/// One fetch, in a task of its own so the pushes go on.
struct Fetch {
    hub: Arc<HubClient>,
    token: DaemonToken,
    inbox: PathBuf,
    target: Target,
}

/// What ended a fetch with no request to the second unit.
enum Stop {
    /// `NO_RELEASE`: the hub does not tell that version now; the next answer may.
    Dropped,
    Refused(TryCause),
}

impl Fetch {
    async fn run(self, request: Request) {
        if let Err(Stop::Refused(cause)) = self.stage(request).await {
            self.keep_refusal(request.version, cause);
        }
    }

    /// Writes the daemon's own refusal, which the next batches report.
    fn keep_refusal(&self, version: Version, cause: TryCause) {
        crate::report::update_refused(version, super::ledger::code(cause));
        let at = chrono::Utc::now().timestamp();
        let refused = Outcome::ended(at, version, (TryResult::Refused, cause), 1);
        let bytes = serde_json::to_vec(&refused).unwrap_or_default();
        if let Err(error) = files::durable(&self.inbox.join(REFUSED_FILE), &bytes, 0o600) {
            crate::report::update_not_written("the refusal", error.kind());
        }
    }

    fn asked(&self, request: Request) -> UpdateRequest {
        UpdateRequest {
            version: request.version.to_string(),
            target: target_text(self.target).to_owned(),
        }
    }

    /// The record, its signature and the file in the folder of the request, and the request last.
    async fn stage(&self, request: Request) -> Result<(), Stop> {
        std::fs::create_dir_all(&self.inbox).map_err(|_| Stop::Refused(TryCause::NoSpace))?;
        let asked = self.asked(request);
        let (record, signature) = self.record(&asked).await?;
        let keys =
            verify::ReleaseKeys::built_in().ok_or(Stop::Refused(TryCause::RecordSignature))?;
        let expected = Expected {
            version: request.version,
            target: self.target,
            program: Program::Daemon,
        };
        let checked = keys
            .check(&record, &signature, expected)
            .map_err(|refusal| Stop::Refused(super::ledger::refused(refusal)))?;
        self.file(&asked, &checked.file).await?;
        let write = |name: &str, bytes: &[u8]| {
            files::durable(&self.inbox.join(name), bytes, 0o600)
                .map_err(|_| Stop::Refused(TryCause::NoSpace))
        };
        write(RECORD_FILE, &record)?;
        write(SIGNATURE_FILE, signature.as_bytes())?;
        write(REQUEST_FILE, &request.bytes())
    }

    async fn record(&self, asked: &UpdateRequest) -> Result<(Vec<u8>, String), Stop> {
        let mut backoff = Backoff::default();
        for _ in 0..TRIES {
            match self.hub.update_record(&self.token, asked).await {
                Answer::Accepted(body) => {
                    let (bytes, signature) = body
                        .parts()
                        .ok_or(Stop::Refused(TryCause::RecordMismatch))?;
                    return Ok((bytes, signature.to_owned()));
                }
                Answer::Refused(RefusalCode::NoRelease) => return Err(Stop::Dropped),
                Answer::Refused(_) | Answer::Failed(_) => wait(&mut backoff).await,
            }
        }
        Err(Stop::Refused(TryCause::FetchFailed))
    }

    async fn file(&self, asked: &UpdateRequest, file: &release_record::File) -> Result<(), Stop> {
        let staged = self.inbox.join(STAGED_FILE);
        let mut backoff = Backoff::default();
        for _ in 0..TRIES {
            let (mut copy, temporary) =
                files::create_next(&staged, 0o600).map_err(|_| Stop::Refused(TryCause::NoSpace))?;
            let mut check = FileCheck::new(file);
            let (mut mismatch, mut full) = (false, false);
            let mut sink = |chunk: &[u8]| {
                use std::io::Write as _;
                mismatch = check.update(chunk).is_err();
                full = !mismatch && copy.write_all(chunk).is_err();
                !mismatch && !full
            };
            let answer = self.hub.update_file(&self.token, asked, &mut sink).await;
            match answer {
                _ if mismatch => return Err(Stop::Refused(TryCause::FileMismatch)),
                _ if full => return Err(Stop::Refused(TryCause::NoSpace)),
                Answer::Accepted(()) => {
                    check
                        .finish()
                        .map_err(|_| Stop::Refused(TryCause::FileMismatch))?;
                    return files::commit(&copy, &temporary, &staged)
                        .map_err(|_| Stop::Refused(TryCause::NoSpace));
                }
                Answer::Refused(RefusalCode::NoRelease) => return Err(Stop::Dropped),
                Answer::Refused(_) | Answer::Failed(_) => wait(&mut backoff).await,
            }
        }
        Err(Stop::Refused(TryCause::FetchFailed))
    }
}

/// The wait of K8 Section 7 after a failure, spread by the middle value: no two daemons fetch one
/// release at the same instant, since their instructions came with their own pushes.
async fn wait(backoff: &mut Backoff) {
    let wait: Duration = backoff.failed(0.5);
    tokio::time::sleep(wait).await;
}
