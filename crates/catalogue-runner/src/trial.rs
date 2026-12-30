//! One test of one recipe: install, answer, restart, answer again, remove.

mod application;
mod files;

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anima_applications::settings::Machine;
use catalogue::Recipe;
use uuid::Uuid;

use crate::{
    engine::{Engine, Fault, Project},
    memory,
    prepare::{self, Prepared},
    report::{Bytes, Measured, NotRun, Outcome, Reason, Report, Step},
    stop::{Stop, Until},
};
use application::Application;
use files::Files;

/// The machine that a test uses.
#[derive(Clone, Debug)]
pub struct Bench {
    pub engine: Engine,
    pub machine: Machine,
    /// The folder below which the test makes its own.
    pub folder: PathBuf,
    /// The folder of the control groups of the kernel.
    pub groups: PathBuf,
    /// The time between two looks for an answer.
    pub pause: Duration,
}

impl Bench {
    /// The machine that the program runs on.
    #[must_use]
    pub fn of_this_machine(folder: PathBuf, docker: PathBuf) -> Option<Self> {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let processors = std::thread::available_parallelism().ok()?.get();
        Some(Self {
            engine: Engine::new(docker, folder.join("docker-configuration")),
            machine: Machine {
                memory_bytes: memory::of_the_machine(&text)?,
                processors: u64::try_from(processors).ok()?,
                // Only a pull of the applications program reads it.
                free_disk_bytes: 0,
                device_groups: Vec::new(),
            },
            folder,
            groups: PathBuf::from("/sys/fs/cgroup"),
            pause: Duration::from_secs(1),
        })
    }
}

/// Why a test ended before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    NotRun(NotRun),
    Failed(Step, Reason),
}

impl From<NotRun> for Ended {
    fn from(reason: NotRun) -> Self {
        Self::NotRun(reason)
    }
}

/// A question to the engine that fails says nothing about the application.
impl From<Fault> for Ended {
    fn from(fault: Fault) -> Self {
        Self::NotRun(match fault {
            Fault::Stopped => NotRun::Interrupted,
            Fault::Late | Fault::Refused | Fault::Unusable => NotRun::EngineNotUsable,
        })
    }
}

impl From<Result<(), Ended>> for Outcome {
    fn from(ended: Result<(), Ended>) -> Self {
        match ended {
            Ok(()) => Self::Passed,
            Err(Ended::NotRun(reason)) => Self::NotRun { reason },
            Err(Ended::Failed(step, reason)) => Self::Failed { step, reason },
        }
    }
}

const LONGEST_PULL: Duration = Duration::from_mins(20);
const LONGEST_REMOVAL: Duration = Duration::from_mins(3);
const LONGEST_QUESTION: Duration = Duration::from_mins(1);

/// Tests `recipe` on `bench`. The clean-up runs in each case after the first file is written.
#[must_use]
pub fn run(recipe: &Recipe, bench: &Bench, stop: &Stop) -> Report {
    let name = format!("anima-{}", Uuid::now_v7().simple());
    let mut measured = Measured::default();
    let folder = bench.folder.join(&name);
    let mut report = Report {
        schema: 1,
        entry: recipe.folder.clone(),
        version: String::new(),
        revision: 0,
        images: Vec::new(),
        outcome: Outcome::Passed,
        removed: true,
        measured: Measured::default(),
    };
    let prepared = match begun(recipe, bench, stop, (&name, &folder)) {
        Ok(prepared) => prepared,
        Err(ended) => {
            report.outcome = Err(ended).into();
            return report;
        }
    };
    report.version.clone_from(&prepared.entry.version);
    report.revision = prepared.entry.anima.revision;
    report.images = prepared
        .images
        .iter()
        .map(|(_, image)| image.clone())
        .collect();

    let tested = Files::written(&folder, &prepared)
        .map_err(|_| Ended::from(NotRun::FilesNotWritten))
        .and_then(|files| tested(bench, stop, (&prepared, &name, &files), &mut measured));
    let project = Project {
        name: &name,
        folder: &folder,
        file: &files::final_form_of(&folder),
    };
    let (cleaned, removed) = removed(&bench.engine, &project, &report.images);
    report.removed = removed;
    report.outcome = tested.and(cleaned).into();
    report.measured = measured;
    report
}

fn begun(
    recipe: &Recipe,
    bench: &Bench,
    stop: &Stop,
    (name, folder): (&str, &Path),
) -> Result<Prepared, Ended> {
    let until = Until::after(LONGEST_QUESTION, Some(stop));
    if !bench.engine.held(None, &until)?.is_empty() {
        return Err(NotRun::EngineNotEmpty.into());
    }
    let binds = folder.join(files::BINDS);
    let binds = binds.to_str().ok_or(NotRun::FilesNotWritten)?;
    Ok(prepare::prepared(recipe, (name, binds), &bench.machine)?)
}

fn tested(
    bench: &Bench,
    stop: &Stop,
    (prepared, name, files): (&Prepared, &str, &Files),
    measured: &mut Measured,
) -> Result<(), Ended> {
    download(bench, stop, prepared, measured)?;
    let application = Application {
        bench,
        stop,
        prepared,
        project: Project {
            name,
            folder: files.folder(),
            file: files.final_form(),
        },
    };
    let result = application.tested(files, measured);
    // After a failure this shows which service was at fault.
    if let Ok(services) = application.states() {
        measured.services = services;
    }
    result
}

fn download(
    bench: &Bench,
    stop: &Stop,
    prepared: &Prepared,
    measured: &mut Measured,
) -> Result<(), Ended> {
    let started = Instant::now();
    let until = Until::after(LONGEST_PULL, Some(stop));
    for (service, image) in &prepared.images {
        bench
            .engine
            .pull(image, &until)
            .map_err(|fault| match fault {
                Fault::Stopped => NotRun::Interrupted,
                Fault::Late | Fault::Refused | Fault::Unusable => NotRun::DownloadFailed,
            })?;
        measured.images.push(Bytes {
            name: service.clone(),
            bytes: bench.engine.image_bytes(image, &until)?,
        });
    }
    measured.download_seconds = Some(started.elapsed().as_secs());
    Ok(())
}

/// Removes the one project of the test, and gives what was wrong with that and whether nothing
/// is left now. The engine was empty before the test, so it must be empty after it; what is not
/// of the project is reported and never touched.
fn removed(engine: &Engine, project: &Project<'_>, images: &[String]) -> (Result<(), Ended>, bool) {
    let until = Until::after(LONGEST_REMOVAL, None);
    let ended = !project.file.is_file() || engine.remove(project, &until).is_ok();
    let empty = || engine.held(None, &until).is_ok_and(|held| held.is_empty());
    let complete = ended && empty();
    if !complete && let Ok(held) = engine.held(Some(project.name), &until) {
        engine.force_remove(&held, &until);
    }
    // An image can have no `rm`, so each image of the entry gets its turn.
    let files_gone = files::deleted(project.folder)
        || images.iter().any(|image| {
            engine
                .delete_as_root(project, (files::BINDS, image), &until)
                .is_ok()
                && files::deleted(project.folder)
        });
    let result = if !complete {
        Err(Ended::Failed(Step::Remove, Reason::LeftBehind))
    } else if !files_gone {
        Err(NotRun::FilesNotDeleted.into())
    } else {
        Ok(())
    };
    (result, files_gone && empty())
}
