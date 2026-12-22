//! Run a managed Compose apply on the authenticated owner socket.
pub mod adoption;
#[cfg(target_os = "linux")]
mod cutover;
pub(in crate::control) mod health;
mod images;
mod link;
pub(in crate::control) mod networks;
pub(in crate::control) mod observe;
mod output;
pub(in crate::control) mod records;
mod retired;

#[cfg(target_os = "linux")]
pub(crate) use cutover::verify_candidate;

use std::{os::unix::net::UnixStream, time::Instant};

use anima_applications_wire::{Decision, Reply};

use crate::{
    Apply, Inventory, PairFile, Records, Refusal,
    execution::{Executor, Fault, files::Store, hosting, process::TAIL_BYTES},
    forms::project_of,
    plan::Folders,
    settings::Machine,
    startup::Ready,
    work::{
        Facts,
        apply::{self, Files, Prepared},
    },
};

use super::{failed, refused, start_failed, wire};

pub(super) fn run(
    (ready, apply): (&Ready, &Apply),
    stream: &mut UnixStream,
    (deadline, configuration): (Instant, bool),
    authorized: impl Fn() -> bool,
) -> Reply {
    let (mut executor, folders) = match open_application(ready, &apply.application, deadline) {
        Ok(open) => open,
        Err(reply) => return reply,
    };
    let project = project_of(&apply.application);
    let inputs = match Inputs::read(ready, &executor, (apply, &project), deadline) {
        Ok(inputs) => inputs,
        Err(fault) => return failed(fault),
    };
    let facts = inputs.facts(ready);
    if let Err(cause) = apply::accepted(apply, &facts) {
        return refused(cause);
    }
    if !authorized() {
        return refused(Refusal::ApplicationsOff);
    }
    let (prepared, cancellable) = match stage(stream, apply, &facts, deadline) {
        Ok(staged) => staged,
        Err(reply) => return reply,
    };
    let link = link::Link::new(stream, &authorized, cancellable);
    let result = execute(
        (ready, &mut executor),
        (&prepared, &project),
        inputs,
        (deadline, &link),
    );
    let cancelled = link.cancelled();
    let recorded = (configuration && result.is_ok())
        .then(|| super::configuration::recorded(executor.store(), &folders, &project))
        .flatten();
    let tail = executor.tail().take();
    drop(executor);
    let services = match result {
        Ok(services) => services,
        Err(_) if cancelled => return Reply::Cancelled,
        Err(failure) => return failure.reply_with(stream, &tail, &prepared.environment),
    };
    drop((tail, prepared));
    applied(
        (ready, &apply.application),
        stream,
        (&services, &project),
        (deadline, authorized, configuration, recorded),
    )
}

pub(super) fn open_application<'a>(
    ready: &'a Ready,
    application: &str,
    deadline: Instant,
) -> Result<(Executor<'a>, Folders), Reply> {
    let paths = ready.paths();
    if !hosting::available(paths) {
        return Err(refused(Refusal::Busy));
    }
    let executor = match ready.executor() {
        Ok(executor) => executor,
        Err(Fault::Storage(std::io::ErrorKind::WouldBlock)) => return Err(refused(Refusal::Busy)),
        Err(fault) => return Err(failed(fault)),
    };
    let folders = paths.application(application);
    if crate::migration::check_start(executor.store(), (&folders, &paths.socket), deadline).is_err()
    {
        return Err(refused(Refusal::MigrationHeld));
    }
    Ok((executor, folders))
}

fn applied(
    (ready, application): (&Ready, &str),
    stream: &mut UnixStream,
    (services, project): (&[String], &str),
    (deadline, authorized, configuration, recorded): (
        Instant,
        impl Fn() -> bool,
        bool,
        Option<anima_applications_wire::configuration::Projection>,
    ),
) -> Reply {
    let folder = ready.paths().application(application).files();
    let health = health::waited(
        (ready.paths(), stream),
        (services, project, &folder),
        deadline,
        authorized,
    );
    if configuration {
        Reply::AppliedWithConfigurationV1 {
            health,
            configuration: recorded,
        }
    } else {
        Reply::Applied { health }
    }
}

/// Remove the images that the apply left unused; a fault leaves them for the next apply.
fn retire(
    ready: &Ready,
    store: &Store<'_>,
    (application, project): (&str, &str),
    deadline: Instant,
) {
    match retired::remove(store, ready.paths(), application, deadline) {
        Ok(0) => {}
        Ok(count) => eprintln!("application_apply project={project} images_removed={count}"),
        Err(fault) => eprintln!("application_apply project={project} images_kept={fault}"),
    }
}

struct Inputs {
    machine: Machine,
    records: Records,
    inventory: Inventory,
}

impl Inputs {
    fn read(
        ready: &Ready,
        executor: &Executor<'_>,
        (apply, project): (&Apply, &str),
        deadline: Instant,
    ) -> Result<Self, Fault> {
        let paths = ready.paths();
        let mut machine = observe::machine(paths, deadline)?;
        machine.networks_in_use =
            networks::in_use(executor.store(), paths, &apply.application, deadline)?;
        Ok(Self {
            machine,
            records: records::read(executor.store(), paths, &apply.application)?,
            inventory: observe::inventory(paths, project, deadline)?,
        })
    }

    fn facts<'a>(&'a self, ready: &'a Ready) -> Facts<'a> {
        Facts {
            settings: ready.settings(),
            paths: ready.paths(),
            inventory: &self.inventory,
            records: &self.records,
            pair: PairFile::Missing,
            machine: &self.machine,
            busy: false,
        }
    }
}

/// The checked files, and whether the daemon started the apply as one that it can cancel.
fn stage(
    stream: &mut UnixStream,
    apply: &Apply,
    facts: &Facts<'_>,
    deadline: Instant,
) -> Result<(Prepared, bool), Reply> {
    wire::send(stream, &Reply::NeedsFiles).map_err(|error| start_failed(error.kind()))?;
    let received = wire::receive_files(stream, apply.environment_sha256.is_some(), deadline)
        .map_err(|error| start_failed(error.kind()))?;
    let files = Files {
        compose: &received.compose,
        environment: received.environment.as_ref().map(|file| file.as_slice()),
    };
    let prepared =
        apply::prepared(apply, &files, facts).map_err(|cause| Failure::Check(cause).reply())?;
    drop(received);
    wire::send(stream, &Reply::Ready).map_err(|error| start_failed(error.kind()))?;
    let decision =
        wire::await_start(stream, deadline).map_err(|error| start_failed(error.kind()))?;
    Ok((prepared, decision == Decision::StartCancellableV1))
}

fn execute(
    (ready, executor): (&Ready, &mut Executor<'_>),
    (prepared, project): (&Prepared, &str),
    mut inputs: Inputs,
    (deadline, link): (Instant, &link::Link<'_>),
) -> Result<Vec<String>, Failure> {
    let paths = ready.paths();
    let mut digests = Vec::with_capacity(prepared.pulls.len());
    for request in &prepared.pulls {
        link.permitted()?;
        if observe::machine(paths, deadline)?.free_disk_bytes
            < ready.settings().limits.free_disk_bytes
        {
            return Err(Refusal::LimitDisk.into());
        }
        link.permitted()?;
        let going_on = || !link.cancel_asked();
        let pulled = images::pull(paths, request, (deadline, executor.tail()), &going_on)?;
        eprintln!(
            "application_apply project={project} image_digest={}",
            pulled.digest
        );
        digests.push(pulled);
    }
    link.permitted()?;
    inputs.inventory = observe::inventory(paths, project, deadline)?;
    let store = executor.store();
    inputs.machine.networks_in_use =
        networks::in_use(store, paths, &prepared.application, deadline)?;
    let plan = apply::planned(prepared, &digests, &inputs.facts(ready))?;
    eprintln!(
        "application_apply project={project} final_form_sha256={}",
        plan.final_form_sha256
    );
    networks::log_notes(
        &format!("application_apply project={project}"),
        &plan.subnet_notes,
    );
    // The only check of the plan of an apply is the one directly before `up`: `starting`.
    let report = executor.run_while(&plan.plan, deadline, || link.starting());
    if let Some(failure) = report.failed {
        return Err(failure.fault.into());
    }
    retire(
        ready,
        executor.store(),
        (&prepared.application, project),
        deadline,
    );
    Ok(plan.services)
}

enum Failure {
    Fault(Fault),
    Check(Refusal),
}

impl Failure {
    /// The reply of a failed run, after the redacted end of its Docker output (R-819).
    fn reply_with(self, stream: &mut UnixStream, tail: &[u8], environment: &[u8]) -> Reply {
        if let Some(text) = output::redacted(tail, environment, tail.len() >= TAIL_BYTES) {
            let _ = wire::send(stream, &Reply::Output { text });
        }
        self.reply()
    }

    fn reply(self) -> Reply {
        match self {
            Self::Fault(fault) => failed(fault),
            Self::Check(cause) => Reply::Failed {
                cause: cause.code().to_owned(),
            },
        }
    }
}

impl From<Fault> for Failure {
    fn from(fault: Fault) -> Self {
        Self::Fault(fault)
    }
}

impl From<Refusal> for Failure {
    fn from(cause: Refusal) -> Self {
        Self::Check(cause)
    }
}
