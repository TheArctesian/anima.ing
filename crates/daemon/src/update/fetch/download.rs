//! One fetch of the record and the file of an instruction, in a task of its own (K8 Section 8.3):
//! at most 3 tries of each, with the waits of K8 Section 7, and the bytes stored in the daemon's own
//! folder. A busy hub ends it at once, with no refusal (ROL-032).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use daemon_core::wire::{DaemonToken, RefusalCode, TryCause, TryResult, UpdateRequest};
use release_record::{Expected, FileCheck, Program, Target, Version};

use super::{SPREAD, TRIES};
use crate::hub::HubClient;
use crate::hub::answer::Answer;
use crate::push::pacing::Backoff;
use crate::update::files;
use crate::update::layout::target_text;
use crate::update::ledger::Outcome;
use crate::update::report::REFUSED_FILE;
use crate::update::request::Request;
use crate::update::unit::{RECORD_FILE, REQUEST_FILE, SIGNATURE_FILE, STAGED_FILE};
use crate::update::verify;

/// One fetch, in a task of its own so the pushes go on.
pub(super) struct Fetch {
    pub(super) hub: Arc<HubClient>,
    pub(super) token: DaemonToken,
    pub(super) inbox: PathBuf,
    pub(super) target: Target,
    pub(super) keys: verify::ReleaseKeys,
}

/// What ended a fetch with no request to the second unit.
enum Stop {
    /// `NO_RELEASE`: the hub does not tell that version now; the next answer may.
    Dropped,
    /// `UNAVAILABLE`: the hub is busy; not a try.
    Busy,
    Refused(TryCause),
}

/// How a fetch ended, for the next instruction.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fetched {
    /// The request is written, the instruction dropped, or the try refused.
    Ended,
    /// The hub was busy for this version.
    Busy(Version),
}

/// Writes the daemon's own refusal, which the next batches report.
pub(super) fn keep_refusal(inbox: &Path, version: Version, cause: TryCause) {
    crate::report::update_refused(version, crate::update::ledger::code(cause));
    let at = chrono::Utc::now().timestamp();
    let refused = Outcome::ended(at, version, (TryResult::Refused, cause), 1);
    let bytes = serde_json::to_vec(&refused).unwrap_or_default();
    if let Err(error) = files::durable(&inbox.join(REFUSED_FILE), &bytes, 0o600) {
        crate::report::update_not_written("the refusal", error.kind());
    }
}

impl Fetch {
    pub(super) async fn run(self, request: Request) -> Fetched {
        match self.stage(request).await {
            Err(Stop::Busy) => return Fetched::Busy(request.version),
            Err(Stop::Refused(cause)) => keep_refusal(&self.inbox, request.version, cause),
            Ok(()) | Err(Stop::Dropped) => {}
        }
        Fetched::Ended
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
        let keys = &self.keys;
        let expected = Expected {
            version: request.version,
            target: self.target,
            program: Program::Daemon,
        };
        let checked = keys
            .check(&record, &signature, expected)
            .map_err(|refusal| Stop::Refused(crate::update::ledger::refused(refusal)))?;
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
                Answer::Refused(RefusalCode::Unavailable) => return Err(Stop::Busy),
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
                Answer::Refused(RefusalCode::Unavailable) => return Err(Stop::Busy),
                Answer::Refused(_) | Answer::Failed(_) => wait(&mut backoff).await,
            }
        }
        Err(Stop::Refused(TryCause::FetchFailed))
    }
}

/// The wait of K8 Section 7 after a failure, spread by the middle value: no two daemons fetch one
/// release at the same instant, since their instructions came with their own pushes.
async fn wait(backoff: &mut Backoff) {
    let wait: Duration = backoff.failed(SPREAD);
    tokio::time::sleep(wait).await;
}
