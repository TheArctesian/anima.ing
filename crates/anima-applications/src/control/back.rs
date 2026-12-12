//! Run `application_back` on the authenticated owner socket (contract K10 Section 6.4.9): the
//! check, the kept files, the start from the daemon, the plan, then the wait for health.
use std::{io, os::unix::net::UnixStream, time::Instant};

use anima_applications_wire::Reply;

use crate::{
    Inventory, PairFile, Records, Refusal,
    execution::{Executor, Fault, hosting},
    forms::project_of,
    settings::Machine,
    startup::Ready,
    work::{
        Facts,
        apply::Planned,
        back::{self, Kept},
    },
};

use super::{
    apply::{health, observe, records},
    failed, refused, start_failed, wire,
};

/// The most bytes of a kept file that the program reads (the limits of an apply).
const KEPT_COMPOSE_BYTES: u64 = anima_applications_wire::MAX_COMPOSE_BYTES as u64;
const KEPT_ENVIRONMENT_BYTES: u64 = anima_applications_wire::MAX_ENVIRONMENT_BYTES as u64;

pub(super) fn run(
    (ready, application): (&Ready, &str),
    stream: &mut UnixStream,
    (deadline, configuration): (Instant, bool),
    authorized: impl Fn() -> bool,
) -> Reply {
    let paths = ready.paths();
    if !hosting::available(paths) {
        return refused(Refusal::Busy);
    }
    let mut executor = match ready.executor() {
        Ok(executor) => executor,
        Err(Fault::Storage(io::ErrorKind::WouldBlock)) => return refused(Refusal::Busy),
        Err(fault) => return failed(fault),
    };
    let folders = paths.application(application);
    if crate::migration::check_start(executor.store(), (&folders, &paths.socket), deadline).is_err()
    {
        return refused(Refusal::MigrationHeld);
    }
    if let Err(reply) = planned(ready, &executor, application, deadline) {
        return reply;
    }
    if !authorized() {
        return refused(Refusal::ApplicationsOff);
    }
    if let Err(error) = wire::send(stream, &Reply::Ready) {
        return start_failed(error.kind());
    }
    if let Err(error) = wire::await_start(stream, deadline) {
        return start_failed(error.kind());
    }
    let planned = match planned(ready, &executor, application, deadline) {
        Ok(planned) => planned,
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
    eprintln!(
        "application_back application={application} final_form_sha256={}",
        planned.final_form_sha256
    );
    let report = executor.run_while(&planned.plan, deadline, permitted);
    if let Some(failure) = report.failed {
        return failed(failure.fault);
    }
    let project = project_of(application);
    let recorded = configuration
        .then(|| super::configuration::recorded(executor.store(), &folders, &project))
        .flatten();
    drop(executor);
    let health = health::waited(
        (paths, stream),
        (&planned.services, &project, &folders.files()),
        deadline,
        authorized,
    );
    if configuration {
        Reply::WentBackWithConfigurationV1 {
            health,
            data_not_restored: planned.holds_volumes,
            configuration: recorded,
        }
    } else {
        Reply::WentBack {
            health,
            data_not_restored: planned.holds_volumes,
        }
    }
}

/// The plan of the facts and the kept files of now.
fn planned(
    ready: &Ready,
    executor: &Executor<'_>,
    application: &str,
    deadline: Instant,
) -> Result<Planned, Reply> {
    let paths = ready.paths();
    let project = project_of(application);
    let observed = || -> Result<(Machine, Records, Inventory), Fault> {
        Ok((
            observe::machine(paths, deadline)?,
            records::read(executor.store(), paths, application)?,
            observe::inventory(paths, &project, deadline)?,
        ))
    };
    let (machine, records, inventory) = observed().map_err(failed)?;
    let facts = Facts {
        settings: ready.settings(),
        paths,
        inventory: &inventory,
        records: &records,
        pair: PairFile::Missing,
        machine,
        busy: false,
    };
    back::accepted(application, &facts).map_err(refused)?;
    let [compose, environment, _] = paths.application(application).kept();
    let read = |path: &str, limit| executor.store().read_small_file(path, limit);
    let compose = read(&compose, KEPT_COMPOSE_BYTES).map_err(failed)?;
    let environment = read(&environment, KEPT_ENVIRONMENT_BYTES).map_err(failed)?;
    let kept = Kept {
        compose: &compose,
        environment: &environment,
    };
    back::prepared(application, &kept, &facts).map_err(|cause| Reply::Failed {
        cause: cause.code().to_owned(),
    })
}
