//! `anima-daemon update`: the second unit of ROL-015, run by `anima-daemon-update.service`.
//!
//! It takes the daemon's request, checks the record and the file by itself (ROL-010), copies the
//! file into its own folder, and replaces the program with one rename (ROL-016) after it keeps the
//! previous file (ROL-017). Then [`watch`](super::watch) checks the new daemon. Each step is written
//! to its own state with `fsync` before the next, so a stop or a loss of power at any point resumes at
//! the next start of the unit, which systemd makes at the start of the machine while `pending` exists.

use std::path::PathBuf;

use daemon_core::wire::{TryCause, TryResult};
use release_record::{Admitted, Target, Version};
use sha2::{Digest as _, Sha256};

use super::files::{self, Hostile, Unread};
use super::layout::{Layout, own_target};
use super::ledger::{self, INSTALLED_FILE, Installed, Outcome, RESULT_FILE, TRIES_FILE, Tries};
use super::machine::{Machine, Systemd};
use super::request::{self, MAX_REQUEST_BYTES, Request};
use super::trial::{Kind, Moment, Phase, Trial};
use super::verify::{self, ReleaseKeys, Stored};
use daemon_core::wire::{MAX_RECORD_BYTES, MAX_SIGNATURE_BYTES};

/// The names of the daemon's files in its folder of the request.
pub const REQUEST_FILE: &str = "request";
pub const RECORD_FILE: &str = "record";
pub const SIGNATURE_FILE: &str = "signature";
pub const STAGED_FILE: &str = "staged";

const STATE_FILE: &str = "state.json";
const CANDIDATE_FILE: &str = "candidate";
/// The SHA-256 of the newest request taken, so one request is taken once.
const TAKEN_FILE: &str = "taken";

/// Why the second unit stopped before a decision. Names a step, never a value of a file.
#[derive(Debug, thiserror::Error)]
pub enum UnitError {
    #[error("a release key of this program does not read")]
    NoKey,
    #[error("this program has no release target")]
    NoTarget,
    #[error("the second unit could not {step}: {kind}")]
    Io {
        step: &'static str,
        kind: std::io::ErrorKind,
    },
}

pub(super) fn io(step: &'static str) -> impl Fn(std::io::Error) -> UnitError {
    move |error| UnitError::Io {
        step,
        kind: error.kind(),
    }
}

/// `anima-daemon update`, as `anima-daemon-update.service` starts it: runs the second unit and
/// ends the process. Each other command line returns at once.
pub fn dispatch() {
    if std::env::args().skip(1).eq(["update"]) {
        std::process::exit(run_system());
    }
}

/// Runs the second unit on this machine: the exit status.
fn run_system() -> i32 {
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));
    let unit = match (ReleaseKeys::built_in(), own_target()) {
        (Some(keys), Some(target)) => Unit {
            layout: Layout::system(),
            keys,
            target,
            built: super::own_version(),
        },
        (None, _) => return failed(&UnitError::NoKey),
        (_, None) => return failed(&UnitError::NoTarget),
    };
    match unit.run(&mut Systemd) {
        Ok(()) => 0,
        Err(error) => failed(&error),
    }
}

fn failed(error: &UnitError) -> i32 {
    eprintln!("anima-daemon update: {error}");
    1
}

/// The second unit: its folders, the keys that it trusts, its target, and the version of this
/// program, which is the installed version while `installed.json` does not exist yet.
pub struct Unit {
    pub layout: Layout,
    pub keys: ReleaseKeys,
    pub target: Target,
    pub built: Option<Version>,
}

impl Unit {
    pub(super) fn own(&self, name: &str) -> PathBuf {
        self.layout.own.join(name)
    }

    /// Resumes a replacement from its state on disk, or takes a new request.
    ///
    /// # Errors
    ///
    /// [`UnitError`] when a file of the replacement cannot be written; systemd starts the unit
    /// again (`Restart=on-failure`), and it resumes.
    pub fn run(&self, machine: &mut impl Machine) -> Result<(), UnitError> {
        let resumed = files::read_own::<Trial>(&self.own(STATE_FILE))
            .filter(|trial| trial.phase != Phase::Done);
        if let Some(mut trial) = resumed {
            let (now_ms, boot) = machine.clock();
            trial.tick(Moment {
                now_ms,
                boot: &boot,
                shutting_down: false,
            });
            if trial.phase == Phase::Checking
                && let Some(ending) = trial.over()
            {
                self.roll_back_files(&mut trial, ending)?;
            }
            self.save(&trial)?;
            machine.ready();
            return self.carry_on(trial, machine);
        }
        self.settle_older()?;
        // A stop between the mark and the first state leaves the mark with no live trial, and the
        // daemon asks for nothing while it is there (U11 final pass, D1).
        self.clear_pending()?;
        machine.ready();
        match self.take(machine)? {
            Some(trial) => self.carry_on(trial, machine),
            None => Ok(()),
        }
    }

    fn carry_on(&self, mut trial: Trial, machine: &mut impl Machine) -> Result<(), UnitError> {
        if trial.phase == Phase::Replacing {
            self.replace(&mut trial)?;
            machine.restart();
        }
        match trial.phase {
            Phase::Checking => self.watch(trial, machine),
            Phase::RolledBack => self.resume_rolled_back(trial, machine),
            Phase::Replacing | Phase::Done => Ok(()),
        }
    }

    pub(super) fn save(&self, trial: &Trial) -> Result<(), UnitError> {
        let bytes = serde_json::to_vec(trial).unwrap_or_default();
        files::durable(&self.own(STATE_FILE), &bytes, 0o600).map_err(io("write its state"))
    }

    /// The request, checked; `None` when there is none to take, or it was refused.
    fn take(&self, machine: &mut impl Machine) -> Result<Option<Trial>, UnitError> {
        let inbox = &self.layout.inbox;
        let raw = match files::read_hostile(inbox, REQUEST_FILE, MAX_REQUEST_BYTES) {
            Ok(raw) => raw,
            Err(Unread::Absent) => return Ok(None),
            Err(Unread::Refused) => {
                eprintln!(
                    "anima-daemon update: the request is not a regular file of at most {MAX_REQUEST_BYTES} bytes"
                );
                return Ok(None);
            }
        };
        let digest = hex(&Sha256::digest(&raw));
        if std::fs::read_to_string(self.own(TAKEN_FILE)).is_ok_and(|taken| taken == digest) {
            return Ok(None);
        }
        files::durable(&self.own(TAKEN_FILE), digest.as_bytes(), 0o600)
            .map_err(io("write the request it took"))?;
        if self.layout.off().exists() {
            eprintln!("anima-daemon update: updates are off at this machine (ROL-028)");
            return Ok(None);
        }
        let Some(asked) = request::parse(&raw) else {
            eprintln!("anima-daemon update: the request does not read");
            return Ok(None);
        };
        let mut tries: Tries = files::read_own(&self.own(TRIES_FILE)).unwrap_or_default();
        if !tries.may_try(asked.version, asked.again) {
            eprintln!(
                "anima-daemon update: {} was tried 2 times and waits for Try again (ROL-032)",
                asked.version
            );
            return Ok(None);
        }
        let Some(installed) = self.installed() else {
            eprintln!(
                "anima-daemon update: the installed version is unknown, so nothing is replaced"
            );
            return Ok(None);
        };
        match self.check(asked, installed) {
            Ok(checked) => self.begin((asked, installed), checked, machine).map(Some),
            Err(cause) => {
                let counted = tries.count(asked.version, asked.again);
                self.save_tries(&tries)?;
                let at = machine.wall();
                self.write_result(&Outcome::ended(
                    at,
                    asked.version,
                    (TryResult::Refused, cause),
                    counted,
                ))?;
                eprintln!(
                    "anima-daemon update: {} refused: {}",
                    asked.version,
                    ledger::code(cause)
                );
                Ok(None)
            }
        }
    }

    /// The installed version and the previous one.
    pub(super) fn installed(&self) -> Option<Installed> {
        files::read_own(&self.own(INSTALLED_FILE)).or_else(|| {
            self.built.map(|version| Installed {
                version,
                previous: None,
            })
        })
    }

    /// ROL-010 on what the daemon stored, then the copy of its file into this unit's folder.
    fn check(&self, asked: Request, installed: Installed) -> Result<(Kind, String), TryCause> {
        let inbox = &self.layout.inbox;
        let record = files::read_hostile(inbox, RECORD_FILE, MAX_RECORD_BYTES)
            .map_err(|_| TryCause::RecordMismatch)?;
        let signature = files::read_hostile(inbox, SIGNATURE_FILE, MAX_SIGNATURE_BYTES)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or(TryCause::RecordSignature)?;
        let stored = Stored {
            record: &record,
            signature: &signature,
        };
        let (checked, admitted) =
            verify::admit(stored, &self.keys, (asked, self.target), installed)
                .map_err(ledger::refused)?;
        let Hostile::Open(staged) = files::open_hostile(inbox, STAGED_FILE, checked.file.size)
        else {
            return Err(TryCause::FileMismatch);
        };
        let candidate = self.own(CANDIDATE_FILE);
        let (mut copy, temporary) =
            files::create_next(&candidate, 0o700).map_err(|_| TryCause::NoSpace)?;
        verify::copy_checked(staged, &mut copy, &checked.file).map_err(|error| match error {
            verify::CopyError::Refused(_) => TryCause::FileMismatch,
            verify::CopyError::Io(_) => TryCause::NoSpace,
        })?;
        files::commit(&copy, &temporary, &candidate).map_err(|_| TryCause::NoSpace)?;
        let kind = match admitted {
            Admitted::Update => Kind::Update,
            Admitted::Rollback => Kind::Rollback,
        };
        Ok((kind, checked.file.sha256))
    }

    fn begin(
        &self,
        (asked, installed): (Request, Installed),
        (kind, sha256): (Kind, String),
        machine: &mut impl Machine,
    ) -> Result<Trial, UnitError> {
        let invocation = machine.show().invocation;
        let (now_ms, boot) = machine.clock();
        let at = Moment {
            now_ms,
            boot: &boot,
            shutting_down: false,
        };
        let mut trial = Trial::begin(kind, (asked.version, installed.version), &invocation, at);
        trial.again = asked.again;
        trial.sha256 = sha256;
        files::durable(&self.layout.pending(), b"", 0o600).map_err(io("mark the replacement"))?;
        self.save(&trial)?;
        eprintln!(
            "anima-daemon update: replaces {} with {}",
            installed.version, asked.version
        );
        Ok(trial)
    }

    pub(super) fn save_tries(&self, tries: &Tries) -> Result<(), UnitError> {
        let bytes = serde_json::to_vec(tries).unwrap_or_default();
        files::durable(&self.own(TRIES_FILE), &bytes, 0o644).map_err(io("write the tries"))
    }

    pub(super) fn write_result(&self, outcome: &Outcome) -> Result<(), UnitError> {
        let bytes = serde_json::to_vec(outcome).unwrap_or_default();
        files::durable(&self.own(RESULT_FILE), &bytes, 0o644).map_err(io("write the result"))
    }

    /// Keeps the previous file and puts the checked copy at the name of the program, once: a
    /// replacement that a stop cut short finds the new file in place and does not link it over the
    /// previous one.
    fn replace(&self, trial: &mut Trial) -> Result<(), UnitError> {
        let (current, previous) = (self.layout.current(), self.layout.previous());
        if digest_of(&current).as_deref() != Some(trial.sha256.as_str()) {
            if !files::same_file(&previous, &current) {
                self.keep_older()?;
                files::link_over(&current, &previous).map_err(io("keep the previous program"))?;
            }
            let candidate =
                std::fs::File::open(self.own(CANDIDATE_FILE)).map_err(io("open the copy"))?;
            let (mut next, temporary) =
                files::create_next(&current, 0o755).map_err(io("write the program"))?;
            std::io::copy(&mut &candidate, &mut next).map_err(io("write the program"))?;
            files::commit(&next, &temporary, &current).map_err(io("rename the program"))?;
        }
        trial.phase = Phase::Checking;
        self.save(trial)
    }
}

pub(super) fn digest_of(path: &std::path::Path) -> Option<String> {
    use std::io::Read as _;
    let mut file = std::fs::File::open(path).ok()?;
    let mut hash = Sha256::new();
    let mut chunk = vec![0; 64 * 1024];
    loop {
        match file.read(&mut chunk).ok()? {
            0 => return Some(hex(&hash.finalize())),
            read => hash.update(&chunk[..read]),
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}
