//! The check of the new daemon by the second unit, and what it does with the verdict of
//! [`trial`](super::trial): keep the new version, roll it back and start the previous one, or put the
//! previous one back and leave it stopped after a stop by a person (ROL-029 to ROL-032, R-899).

use daemon_core::wire::{TryCause, TryResult};

use super::files::{self, Unread};
use super::ledger;
use super::ledger::{INSTALLED_FILE, Installed, Outcome, TRIES_FILE, Tries};
use super::machine::Machine;
use super::trial::{Ending, Kind, MAX_MARK_BYTES, Mark, Moment, Phase, Trial, Verdict};
use super::unit::{Unit, UnitError, io};

/// The name of the check mark in the daemon's folder of the check.
pub const MARK_FILE: &str = "good";
/// How long the previous version may take to pass its own check after a rollback, in looks of
/// 0.2 s (60 s, as U3).
const PREVIOUS_LOOKS: u32 = 300;
/// The state is written at least once in this many looks (1 s), and at each change of a count.
const SAVE_LOOKS: u32 = 5;

const fn cause_of(ending: Ending) -> TryCause {
    match ending {
        Ending::StartFailed => TryCause::StartFailed,
        Ending::NoCheck => TryCause::NoCheck,
    }
}

impl Unit {
    /// The mark of the daemon, read as hostile input.
    fn mark(&self) -> Option<Mark> {
        match files::read_hostile(&self.layout.check, MARK_FILE, MAX_MARK_BYTES) {
            Ok(raw) => Mark::parse(&raw),
            Err(Unread::Absent | Unread::Refused) => None,
        }
    }

    /// Looks at the daemon unit until the verdict, writing the counts to disk as they change.
    pub(super) fn watch(
        &self,
        mut trial: Trial,
        machine: &mut impl Machine,
    ) -> Result<(), UnitError> {
        let mut looks = 0_u32;
        loop {
            let view = machine.show();
            let (now_ms, boot) = machine.clock();
            let shutting_down = view.is_stopped() && machine.shutting_down();
            let at = Moment {
                now_ms,
                boot: &boot,
                shutting_down,
            };
            let counts = (trial.starts, trial.failed);
            let verdict = trial.step(&view, self.mark().as_ref(), at);
            looks += 1;
            if counts != (trial.starts, trial.failed) || looks.is_multiple_of(SAVE_LOOKS) {
                self.save(&trial)?;
            }
            match verdict {
                None => machine.pause(),
                Some(Verdict::Passed) => return self.passed(trial, machine),
                Some(Verdict::RollBack(ending)) => {
                    self.roll_back_files(&mut trial, ending)?;
                    return self.after_rollback(trial, machine);
                }
                Some(Verdict::LeftStopped) => return self.left_stopped(trial),
            }
        }
    }

    /// The new version passed its check: it becomes the updater, and the installed version.
    fn passed(&self, trial: Trial, machine: &mut impl Machine) -> Result<(), UnitError> {
        let layout = &self.layout;
        files::link_over(&layout.current(), &layout.updater()).map_err(io("keep the updater"))?;
        files::remove(&layout.older()).map_err(io("remove the older program"))?;
        let installed = Installed {
            version: trial.version,
            previous: Some(trial.left),
        };
        let bytes = serde_json::to_vec(&installed).unwrap_or_default();
        files::durable(&self.own(INSTALLED_FILE), &bytes, 0o644)
            .map_err(io("write the installed version"))?;
        let mut tries: Tries = files::read_own(&self.own(TRIES_FILE)).unwrap_or_default();
        let at = machine.wall();
        let outcome = match trial.kind {
            Kind::Update => {
                Outcome::installed(at, trial.version, tries.count(trial.version, trial.again))
            }
            Kind::Rollback => {
                let count = tries.of(trial.left).max(1);
                Outcome::ended(
                    at,
                    trial.left,
                    (TryResult::RolledBack, TryCause::Asked),
                    count,
                )
            }
        };
        self.save_tries(&tries)?;
        eprintln!("anima-daemon update: {} passed its check", trial.version);
        self.finish(trial, Some(&outcome))
    }

    /// Puts the previous program back with one rename (ROL-016, ROL-031).
    pub(super) fn roll_back_files(
        &self,
        trial: &mut Trial,
        ending: Ending,
    ) -> Result<(), UnitError> {
        let layout = &self.layout;
        files::link_over(&layout.previous(), &layout.current())
            .map_err(io("put the previous program back"))?;
        trial.phase = Phase::RolledBack;
        trial.ending = Some(ending);
        self.save(trial)?;
        self.settle_older()?;
        eprintln!(
            "anima-daemon update: {} rolled back: {}",
            trial.version,
            ledger::code(cause_of(ending))
        );
        Ok(())
    }

    /// Keeps the previous version aside before the program becomes the previous one (ROL-017).
    pub(super) fn keep_older(&self) -> Result<(), UnitError> {
        let layout = &self.layout;
        if layout.previous().exists() {
            files::link_over(&layout.previous(), &layout.older())
                .map_err(io("keep the older program"))?;
        }
        Ok(())
    }

    /// Once the previous version is the program again, the version kept aside is the previous one
    /// again. While the program and the previous file differ it does nothing, so it is safe at
    /// each start of the second unit, also after a loss of power.
    pub(super) fn settle_older(&self) -> Result<(), UnitError> {
        let layout = &self.layout;
        if layout.older().exists() && files::same_file(&layout.previous(), &layout.current()) {
            files::link_over(&layout.older(), &layout.previous())
                .map_err(io("put the older program back"))?;
            files::remove(&layout.older()).map_err(io("put the older program back"))?;
        }
        Ok(())
    }

    /// Starts the previous version, waits for its own check, and writes the result of the try.
    pub(super) fn after_rollback(
        &self,
        trial: Trial,
        machine: &mut impl Machine,
    ) -> Result<(), UnitError> {
        machine.restart();
        let mut passed = false;
        for _ in 0..PREVIOUS_LOOKS {
            let view = machine.show();
            let mark = self.mark();
            if view.is_active()
                && mark.is_some_and(|mark| {
                    mark.version == trial.left && mark.invocation == view.invocation
                })
            {
                passed = true;
                break;
            }
            machine.pause();
        }
        if !passed {
            eprintln!(
                "anima-daemon update: the previous version {} gave no check mark in 60 s",
                trial.left
            );
        }
        let mut tries: Tries = files::read_own(&self.own(TRIES_FILE)).unwrap_or_default();
        let counted = tries.count(trial.version, trial.again);
        self.save_tries(&tries)?;
        let cause = cause_of(trial.ending.unwrap_or(Ending::StartFailed));
        let outcome = Outcome::ended(
            machine.wall(),
            trial.version,
            (TryResult::RolledBack, cause),
            counted,
        );
        self.finish(trial, Some(&outcome))
    }

    /// A person stopped the daemon: the previous version goes back and stays stopped. The stop is
    /// not a try, so the result of the newest try stays as it was (R-899).
    fn left_stopped(&self, mut trial: Trial) -> Result<(), UnitError> {
        let layout = &self.layout;
        files::link_over(&layout.previous(), &layout.current())
            .map_err(io("put the previous program back"))?;
        self.settle_older()?;
        eprintln!(
            "anima-daemon update: the daemon was stopped during the check of {}; the previous version is back and stays stopped",
            trial.version
        );
        trial.phase = Phase::RolledBack;
        self.finish(trial, None)
    }

    fn finish(&self, mut trial: Trial, outcome: Option<&Outcome>) -> Result<(), UnitError> {
        if let Some(outcome) = outcome {
            self.write_result(outcome)?;
        }
        trial.phase = Phase::Done;
        self.save(&trial)?;
        files::remove(&self.layout.pending()).map_err(io("remove the mark of the replacement"))?;
        files::fsync_folder(&self.layout.pending())
            .map_err(io("remove the mark of the replacement"))
    }
}
