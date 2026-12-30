//! The application under test, from its first start to the end of its second.

use std::{
    fs, io,
    net::SocketAddr,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use super::{Bench, Ended, LONGEST_QUESTION, files::Files};
use crate::{
    engine::{Container, Fault, Project},
    memory,
    prepare::{Mounted, Place, Prepared},
    probe,
    report::{EndState, Measured, NotRun, Reason, Step, VolumeUse},
    stop::{Stop, Until},
};

const MARKER: &str = ".anima-catalogue-test";
const LONGEST_LOOK: Duration = Duration::from_secs(10);

pub(super) struct Application<'a> {
    pub bench: &'a Bench,
    pub stop: &'a Stop,
    pub prepared: &'a Prepared,
    pub project: Project<'a>,
}

impl Application<'_> {
    pub(super) fn tested(&self, files: &Files, measured: &mut Measured) -> Result<(), Ended> {
        let first = self.answered(Step::Install);
        // An application that failed for its memory is the one whose peak matters most.
        let peak = self.peak();
        measured.peak_memory_bytes = peak;
        measured.answer_seconds = Some(first?);
        self.mark(files)?;
        let again = self.answered(Step::Restart);
        measured.peak_memory_bytes = peak.max(self.peak());
        measured.answer_again_seconds = Some(again?);
        for mounted in &self.prepared.marked {
            self.check_mark(mounted, files)?;
            measured.kept_volumes.push(mounted.volume.clone());
        }
        measured.volumes = self.volumes()?;
        Ok(())
    }

    fn question(&self) -> Until<'_> {
        Until::after(LONGEST_QUESTION, Some(self.stop))
    }

    fn containers(&self) -> Result<Vec<Container>, Fault> {
        self.bench
            .engine
            .containers(self.project.name, &self.question())
    }

    /// Starts the application and gives the seconds until its healthy answer.
    fn answered(&self, step: Step) -> Result<u64, Ended> {
        let limit = self.prepared.entry.anima.test.limit_seconds;
        let started = Instant::now();
        let until = Until::after(Duration::from_secs(limit.into()), Some(self.stop));
        self.bench
            .engine
            .start(&self.project, step == Step::Restart, &until)
            .map_err(|fault| match fault {
                Fault::Refused => Ended::Failed(step, Reason::NotStarted),
                // Compose waits for the health of a service that another one needs.
                Fault::Late => Ended::Failed(step, Reason::NotHealthy),
                Fault::Stopped | Fault::Unusable => fault.into(),
            })?;
        let mut reason = Reason::NotHealthy;
        loop {
            if until.left().is_zero() {
                return Err(Ended::Failed(step, reason));
            }
            let containers = self.containers()?;
            if self.are_ready(&containers) {
                reason = Reason::NoAnswer;
                if self.answers(&containers, &until) {
                    return Ok(started.elapsed().as_secs());
                }
            }
            thread::sleep(self.bench.pause.min(until.left()));
        }
    }

    fn are_ready(&self, containers: &[Container]) -> bool {
        self.prepared.images.iter().all(|(service, _)| {
            let mut own = containers
                .iter()
                .filter(|container| container.service == *service)
                .peekable();
            own.peek().is_some() && own.all(Container::is_ready)
        })
    }

    fn answers(&self, containers: &[Container], until: &Until<'_>) -> bool {
        let test = &self.prepared.entry.anima.test;
        let address = match self.prepared.place {
            Place::Machine(address) => Some(address),
            Place::Container => containers
                .iter()
                .find(|container| container.service == test.service)
                .and_then(|container| Some(SocketAddr::new(container.address?, test.port))),
        };
        address.is_some_and(|address| {
            let limit = until.left().min(LONGEST_LOOK);
            !limit.is_zero() && probe::answers(test, address, limit)
        })
    }

    fn mark(&self, files: &Files) -> Result<(), Ended> {
        let marker = files
            .marker(self.project.name)
            .map_err(|_| NotRun::FilesNotWritten)?;
        for mounted in &self.prepared.marked {
            let inside = self.path_of(mounted)?;
            self.bench
                .engine
                .copy(text(&marker)?, &inside, &self.question())?;
        }
        Ok(())
    }

    fn check_mark(&self, mounted: &Mounted, files: &Files) -> Result<(), Ended> {
        let lost = Ended::Failed(Step::Restart, Reason::FileLost);
        let returned = files.returned();
        if let Err(error) = fs::remove_file(&returned)
            && error.kind() != io::ErrorKind::NotFound
        {
            return Err(NotRun::FilesNotWritten.into());
        }
        let inside = self.path_of(mounted)?;
        self.bench
            .engine
            .copy(&inside, text(&returned)?, &self.question())
            .map_err(|fault| match fault {
                Fault::Refused => lost,
                other => other.into(),
            })?;
        match fs::read_to_string(&returned) {
            Ok(content) if content == self.project.name => Ok(()),
            _ => Err(lost),
        }
    }

    /// The marker in the container that has the volume now: a restart makes a new container.
    fn path_of(&self, mounted: &Mounted) -> Result<String, Ended> {
        let containers = self.containers()?;
        let container = containers
            .iter()
            .find(|container| container.service == mounted.service)
            .ok_or(NotRun::EngineNotUsable)?;
        Ok(format!("{}:{}/{MARKER}", container.id, mounted.target))
    }

    fn peak(&self) -> Option<u64> {
        let containers = self.containers().ok()?;
        let peaks: Vec<u64> = containers
            .iter()
            .filter_map(|container| memory::peak(&self.bench.groups, &container.id))
            .collect();
        (!peaks.is_empty() && peaks.len() == containers.len()).then(|| peaks.iter().sum())
    }

    fn volumes(&self) -> Result<Vec<VolumeUse>, Ended> {
        let own = format!("{}_", self.project.name);
        let sizes = self.bench.engine.volume_sizes(&self.question())?;
        Ok(sizes
            .into_iter()
            .filter_map(|volume| {
                Some(VolumeUse {
                    name: volume.name.strip_prefix(&own)?.to_owned(),
                    size: volume.size,
                })
            })
            .collect())
    }

    pub(super) fn states(&self) -> Result<Vec<EndState>, Fault> {
        let containers = self
            .bench
            .engine
            .containers(self.project.name, &Until::after(LONGEST_QUESTION, None))?;
        Ok(containers
            .into_iter()
            .map(|container| EndState {
                service: container.service,
                status: container.status,
                health: container.health,
                exit_code: container.exit_code,
                out_of_memory: container.out_of_memory,
                restarts: container.restarts,
            })
            .collect())
    }
}

fn text(path: &Path) -> Result<&str, Ended> {
    path.to_str().ok_or(Ended::NotRun(NotRun::FilesNotWritten))
}
