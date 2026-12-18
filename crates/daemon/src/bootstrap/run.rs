//! One run of the bootstrap: read the journal, find the installation, decide, then install the
//! layout of the second unit, check the new daemon, and keep it or put the legacy one back.

use std::path::PathBuf;

use release_record::{Checked, Target};

use super::check::Failure;
use super::files;
use super::journal::{self, Action, Journal, Phase};
use super::layout::{DAEMON_UNIT, Paths, UPDATE_PATH_FILE, UPDATE_UNIT_FILE};
use super::legacy::{self, Found, Refusal, UnitFacts};
use super::machine::{self, Machine};
use super::release::{ReleaseError, ReleaseFolder};
use super::rollback::{self, RollbackError};
use super::setup::{self, HomeError};
use crate::update::ReleaseKeys;

/// The facts of one machine and the release, which the command gathers at its edge.
pub struct Bootstrap {
    pub paths: Paths,
    /// The keys of the releases: those of the second unit (R-900 item 1).
    pub keys: ReleaseKeys,
    pub target: Target,
    pub release: ReleaseFolder,
    /// The user id of the daemon's account.
    pub account: u32,
    /// The user units of the daemon that were found, for the message of a refusal.
    pub user_units: Vec<PathBuf>,
}

/// How a run ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The new daemon passed its check. `dropped` names the directives of the legacy unit that the
    /// new unit does not hold.
    Kept {
        dropped: Vec<String>,
    },
    AlreadyDone,
    /// The new daemon failed its check, and the legacy installation is back.
    RolledBack(Failure),
    /// `--plan`: what a run would do; nothing changed.
    Planned(Action),
}

#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    #[error("{0}")]
    Refused(#[from] Refusal),
    #[error("{0}")]
    Release(#[from] ReleaseError),
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("{0}")]
    Rollback(#[from] RollbackError),
    #[error("the journal {} does not read: look at it, remove it, then run again", .0.display())]
    Journal(PathBuf),
    #[error("the bootstrap could not {step}: {kind}")]
    Io {
        step: &'static str,
        kind: std::io::ErrorKind,
    },
}

fn io(step: &'static str) -> impl Fn(std::io::Error) -> BootstrapError {
    move |error| BootstrapError::Io {
        step,
        kind: error.kind(),
    }
}

impl Bootstrap {
    /// # Errors
    /// [`BootstrapError`] for a refusal before any change, or for a failure after which the
    /// legacy installation was put back (or could not be: then it says which step).
    pub fn run(&self, machine: &mut impl Machine, plan: bool) -> Result<Outcome, BootstrapError> {
        self.run_with(machine, plan, None)
    }

    /// [`Bootstrap::run`] with the release that the caller checked already: the SHA-256 that it
    /// showed and the record that is installed come from one check (S6 of the U28 review).
    ///
    /// # Errors
    /// As [`Bootstrap::run`].
    pub fn run_with(
        &self,
        machine: &mut impl Machine,
        plan: bool,
        checked: Option<&Checked>,
    ) -> Result<Outcome, BootstrapError> {
        let journal = self.journal()?;
        let action = journal::decide(
            journal.as_ref(),
            &self.found(machine)?,
            &self.paths.current(),
        );
        if plan {
            return Ok(Outcome::Planned(action));
        }
        match (action, journal) {
            (Action::RollBackFirst, Some(before)) => {
                rollback::roll_back(&self.paths, &before, machine)?;
                eprintln!(
                    "anima-daemon bootstrap: the run before had stopped; the legacy daemon is back"
                );
                self.run_with(machine, false, checked)
            }
            (Action::Begin { legacy_program }, _) => {
                let checked = match checked {
                    Some(checked) => checked.clone(),
                    None => self.release.verify(&self.keys, self.target)?,
                };
                self.begin(legacy_program, &checked, machine)
            }
            (Action::AlreadyDone, _) => Ok(Outcome::AlreadyDone),
            (Action::Refuse(refusal), _) => Err(refusal.into()),
            (Action::RollBackFirst, None) => Err(BootstrapError::Journal(self.paths.journal())),
        }
    }

    fn journal(&self) -> Result<Option<Journal>, BootstrapError> {
        match files::read_plain(&self.paths.journal(), 64 * 1024) {
            Ok(bytes) => journal::parse(&bytes)
                .map(Some)
                .ok_or_else(|| BootstrapError::Journal(self.paths.journal())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(BootstrapError::Journal(self.paths.journal())),
        }
    }

    /// The installation, from the unit that systemd loaded and its drop-in files.
    fn found(&self, machine: &mut impl Machine) -> Result<Found, BootstrapError> {
        let shown = machine
            .show(DAEMON_UNIT)
            .map_err(io("ask systemd for the daemon unit"))?;
        let facts = if shown.fragment.is_empty() {
            None
        } else if std::path::Path::new(&shown.fragment) != self.paths.unit(DAEMON_UNIT) {
            return Ok(Found::Refused(Refusal::Elsewhere(shown.fragment.into())));
        } else {
            let mut facts = unit_facts(&self.paths.unit(DAEMON_UNIT))?;
            for drop_in in &shown.drop_ins {
                let more = unit_facts(drop_in)?;
                if let Some(directive) = more.reaches_new_unit {
                    let file = drop_in.clone();
                    return Ok(Found::Refused(Refusal::DropIn { file, directive }));
                }
                facts = facts.with(more);
            }
            Some(facts)
        };
        let update_units = setup::update_units(&self.paths);
        Ok(legacy::classify(
            facts.as_ref(),
            &self.paths,
            update_units,
            &self.user_units,
        ))
    }

    fn begin(
        &self,
        legacy_program: PathBuf,
        checked: &Checked,
        machine: &mut impl Machine,
    ) -> Result<Outcome, BootstrapError> {
        let new_unit = setup::daemon_unit(&self.paths)
            .map_err(|_| io("render the daemon unit")(std::io::ErrorKind::InvalidData.into()))?;
        let (staged, legacy, journal) = self.prepare(legacy_program, checked, machine)?;
        let installed = self.install(staged, &new_unit, machine);
        let verdict = installed.and_then(|()| {
            self.write(&Journal {
                phase: Phase::Checking,
                ..journal.clone()
            })?;
            machine::watch(machine, &self.paths.mark(), checked.record.version)
                .map_err(io("ask systemd for the daemon unit"))
        });
        match verdict {
            Ok(None) => self.keep(&journal, legacy::dropped(&legacy, &new_unit), machine),
            Ok(Some(failure)) => {
                rollback::roll_back(&self.paths, &journal, machine)?;
                Ok(Outcome::RolledBack(failure))
            }
            Err(error) => {
                rollback::roll_back(&self.paths, &journal, machine)?;
                Err(error)
            }
        }
    }

    /// Every check before the first write (ROL-011), then the checked copy of the program and the
    /// copy of the legacy unit, then the journal: the copy of the unit is always older than the
    /// journal that names it (S4 of the U28 review). Gives the copy, the text of the legacy unit
    /// and the journal.
    fn prepare(
        &self,
        legacy_program: PathBuf,
        checked: &Checked,
        machine: &mut impl Machine,
    ) -> Result<(Staged, String, Journal), BootstrapError> {
        let paths = &self.paths;
        setup::home_ready(paths, self.account)?;
        if paths.current().exists() {
            return Err(Refusal::Occupied(paths.current()).into());
        }
        if !files::closed_path(&paths.update.units) {
            return Err(Refusal::ProgramFolder(paths.update.units.clone()).into());
        }
        let made_programs = !paths.update.programs.exists();
        let made_update_units = !setup::update_units(paths);
        let made_update_state = !paths.update.own.exists();
        // The copy is checked before the journal and before systemd is asked for anything, so a
        // file that is not that of the record leaves the legacy daemon running (ROL-011).
        let staged = self.stage(checked, made_programs)?;
        let kept = own_folder(paths)
            .and_then(|()| {
                machine
                    .systemctl(&["is-enabled", DAEMON_UNIT])
                    .map_err(io("ask systemd whether the daemon unit is enabled"))
            })
            .and_then(|enabled| {
                setup::keep_legacy_unit(paths, enabled).map_err(io("keep the legacy unit"))
            });
        let (legacy, legacy_unit) = kept.inspect_err(|_| self.unstage(made_programs))?;
        let journal = Journal {
            phase: Phase::Installing,
            version: checked.record.version.to_string(),
            legacy_program,
            made_programs,
            made_update_units,
            made_update_state,
            legacy_unit,
        };
        self.write(&journal)
            .inspect_err(|_| self.unstage(made_programs))?;
        Ok((staged, legacy, journal))
    }

    /// The checked copy of the program, next to its place. A refused copy leaves no file.
    fn stage(&self, checked: &Checked, made_programs: bool) -> Result<Staged, BootstrapError> {
        let paths = &self.paths;
        let parent = paths
            .update
            .programs
            .parent()
            .unwrap_or(&paths.update.programs);
        if !files::closed_path(parent) {
            return Err(Refusal::ProgramFolder(paths.update.programs.clone()).into());
        }
        files::make_folder(&paths.update.programs, 0o755).map_err(io("make the program folder"))?;
        if !files::closed_folder(&paths.update.programs) {
            return Err(Refusal::ProgramFolder(paths.update.programs.clone()).into());
        }
        self.release
            .stage(checked, &paths.current())
            .map_err(|error| {
                self.unstage(made_programs);
                error.into()
            })
    }

    /// Removes the copy of [`Bootstrap::stage`], and its folder when this run made it: the steps
    /// before the journal leave no file.
    fn unstage(&self, made_programs: bool) {
        let programs = &self.paths.update.programs;
        let _ = files::remove(&files::next_to(&self.paths.current(), ".next"));
        if made_programs {
            let _ = std::fs::remove_dir(programs);
        }
    }

    /// Writes the layout and starts the new daemon.
    fn install(
        &self,
        staged: Staged,
        new_unit: &str,
        machine: &mut impl Machine,
    ) -> Result<(), BootstrapError> {
        let paths = &self.paths;
        setup::put_programs(paths, staged).map_err(io("install the program"))?;
        setup::put_update_units(paths).map_err(io("install the update units"))?;
        systemctl(machine, &["stop", DAEMON_UNIT], "stop the legacy daemon")?;
        setup::put_daemon_unit(paths, new_unit).map_err(io("install the daemon unit"))?;
        systemctl(machine, &["daemon-reload"], "reload systemd")?;
        let _ = machine.systemctl(&["reset-failed", DAEMON_UNIT]);
        let enable = ["enable", DAEMON_UNIT, UPDATE_UNIT_FILE, UPDATE_PATH_FILE];
        systemctl(machine, &enable, "enable the units")?;
        systemctl(machine, &["start", DAEMON_UNIT], "start the new daemon")
    }

    fn keep(
        &self,
        journal: &Journal,
        dropped: Vec<String>,
        machine: &mut impl Machine,
    ) -> Result<Outcome, BootstrapError> {
        if let Err(error) = systemctl(
            machine,
            &["start", UPDATE_PATH_FILE],
            "start the update path unit",
        ) {
            rollback::roll_back(&self.paths, journal, machine)?;
            return Err(error);
        }
        self.write(&Journal {
            phase: Phase::Kept,
            ..journal.clone()
        })?;
        Ok(Outcome::Kept { dropped })
    }

    fn write(&self, journal: &Journal) -> Result<(), BootstrapError> {
        files::durable(&self.paths.journal(), &journal::render(journal), 0o600)
            .map_err(io("write the journal"))
    }
}

/// The copy of the program next to its place, and its temporary path.
type Staged = (std::fs::File, PathBuf);

/// Makes the bootstrap's own folder, which must be closed to each other account (S6).
///
/// # Errors
/// `Refused(OwnFolder)` for a folder that is not so; the error of the write.
pub fn own_folder(paths: &Paths) -> Result<(), BootstrapError> {
    files::make_folder(&paths.own, 0o700).map_err(io("make the folder of the bootstrap"))?;
    if !files::closed_path(&paths.own) || !files::private_folder(&paths.own) {
        return Err(Refusal::OwnFolder(paths.own.clone()).into());
    }
    Ok(())
}

fn unit_facts(path: &std::path::Path) -> Result<UnitFacts, BootstrapError> {
    let bytes = files::read_plain(path, 64 * 1024).map_err(io("read the daemon unit"))?;
    Ok(legacy::read_unit(&String::from_utf8_lossy(&bytes)))
}

fn systemctl(
    machine: &mut impl Machine,
    args: &[&str],
    step: &'static str,
) -> Result<(), BootstrapError> {
    match machine.systemctl(args) {
        Ok(true) => Ok(()),
        Ok(false) => Err(BootstrapError::Io {
            step,
            kind: std::io::ErrorKind::Other,
        }),
        Err(error) => Err(io(step)(error)),
    }
}
