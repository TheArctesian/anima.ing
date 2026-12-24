//! Run `adopted_apply` on the authenticated owner socket (contract K10 Section 6.4.7): the check,
//! the start from the daemon, the check again with the facts of that moment, the command from the
//! recorded paths, then the wait for health. Also the list of adopted projects (Section 7).
use std::{io, os::unix::net::UnixStream, time::Instant};

use anima_applications_wire::{AdoptedList, AdoptedProject, Health, Reply};

use crate::{
    AdoptedAction, PairFile, Plan, Records, Settings,
    execution::{Fault, hosting},
    startup::Ready,
    work::{Facts, adopted},
};

use super::{
    apply::{health, observe},
    failed, refused, start_failed, wire,
};

/// The parameters of one `adopted_apply`.
pub(super) struct Adopted<'a> {
    pub project: &'a str,
    pub action: AdoptedAction,
    pub pull: bool,
}

impl<'a> Adopted<'a> {
    pub(super) fn of(work: &'a crate::Work) -> Option<Self> {
        match work {
            crate::Work::Adopted {
                project,
                action,
                pull,
            } => Some(Self {
                project: project.as_str(),
                action: *action,
                pull: *pull,
            }),
            _ => None,
        }
    }
}

/// The adopted projects of the settings that the hub accepts (Section 7, "The adopted list").
pub(super) fn list(settings: &Settings) -> Reply {
    let projects = settings.adopted.iter().map(|adopted| AdoptedProject {
        name: adopted.name.clone(),
        folder: adopted.folder.clone(),
        files: adopted.files.clone(),
    });
    Reply::Adopted {
        list: AdoptedList::of(projects),
    }
}

pub(super) fn run(
    (ready, work): (&Ready, &Adopted<'_>),
    stream: &mut UnixStream,
    deadline: Instant,
    authorized: impl Fn() -> bool,
) -> Reply {
    if !hosting::available(ready.paths()) {
        return refused(crate::Refusal::Busy);
    }
    let mut executor = match ready.executor() {
        Ok(executor) => executor,
        Err(Fault::Storage(io::ErrorKind::WouldBlock)) => return refused(crate::Refusal::Busy),
        Err(fault) => return failed(fault),
    };
    if let Err(reply) = planned(ready, work, deadline) {
        return reply;
    }
    if !authorized() {
        return refused(crate::Refusal::ApplicationsOff);
    }
    if let Err(error) = wire::send(stream, &Reply::Ready) {
        return start_failed(error.kind());
    }
    if let Err(error) = wire::await_start(stream, deadline) {
        return start_failed(error.kind());
    }
    let plan = match planned(ready, work, deadline) {
        Ok(plan) => plan,
        Err(Reply::Refused { .. }) => return failed(Fault::CommandFailed),
        Err(reply) => return reply,
    };
    let permitted = || {
        if authorized() && wire::connected(stream) {
            Ok(())
        } else {
            Err(Fault::CommandFailed)
        }
    };
    let report = executor.run_while(&plan, deadline, permitted);
    drop(executor);
    if let Some(failure) = report.failed {
        return failed(failure.fault);
    }
    if work.action == AdoptedAction::Stop {
        return Reply::Applied {
            health: Health::NotWaited,
        };
    }
    let folder = ready
        .settings()
        .adopted_project(work.project)
        .map_or("", |adopted| adopted.folder.as_str());
    health::adopted(
        (ready.paths(), stream),
        (work.project, folder),
        deadline,
        authorized,
    )
}

/// The plan of the facts of now: the recorded paths, never the labels (R-211).
fn planned(ready: &Ready, work: &Adopted<'_>, deadline: Instant) -> Result<Plan, Reply> {
    let paths = ready.paths();
    let machine = observe::machine(paths, deadline).map_err(failed)?;
    let inventory = observe::inventory(paths, work.project, deadline).map_err(failed)?;
    let records = Records::default();
    let facts = Facts {
        settings: ready.settings(),
        paths,
        inventory: &inventory,
        records: &records,
        pair: PairFile::Missing,
        machine: &machine,
        busy: false,
    };
    adopted::applied(work.project, (work.action, work.pull), &facts).map_err(refused)
}
