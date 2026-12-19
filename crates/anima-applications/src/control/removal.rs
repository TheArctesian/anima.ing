//! Run `application_remove` on the authenticated owner socket (contract K10 Section 6.4.8): the
//! check, the start from the daemon, the check again with the facts of that moment, then the plan.
use std::{io, os::unix::net::UnixStream, time::Instant};

use anima_applications_wire::{Count, Removed, Reply};

use crate::{
    Inventory, Network, PairFile, Paths, Plan, Refusal, Removal, Step, Volume,
    execution::{Executor, Fault, check_socket, hosting, process},
    forms::{is_engine_name, project_of},
    startup::Ready,
    work::{Facts, removal},
};

use super::{
    apply::{observe, records},
    failed, refused, start_failed, wire,
};

#[cfg(target_os = "linux")]
mod measure;

/// The most networks or volumes of one project that the program reads.
const NAMES: usize = 256;

pub(super) fn run(
    (ready, removal): (&Ready, &Removal),
    stream: &mut UnixStream,
    deadline: Instant,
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
    let folders = paths.application(&removal.application);
    if crate::migration::check_start(executor.store(), (&folders, &paths.socket), deadline).is_err()
    {
        return refused(Refusal::MigrationHeld);
    }
    if let Err(reply) = planned(ready, &executor, removal, deadline) {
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
    let (plan, inventory) = match planned(ready, &executor, removal, deadline) {
        Ok(planned) => planned,
        Err(Reply::Refused { .. }) => return failed(Fault::CommandFailed),
        Err(reply) => return reply,
    };
    run_plan(
        (ready, &mut executor, removal),
        (&plan, &inventory),
        (stream, deadline),
        authorized,
    )
}

fn run_plan(
    (ready, executor, removal): (&Ready, &mut Executor<'_>, &Removal),
    (plan, inventory): (&Plan, &Inventory),
    (stream, deadline): (&UnixStream, Instant),
    authorized: impl Fn() -> bool,
) -> Reply {
    #[cfg(not(target_os = "linux"))]
    let _ = ready;
    #[cfg(target_os = "linux")]
    let measurement = measurement(ready, removal, inventory, deadline);
    #[cfg(target_os = "linux")]
    let continuous = std::cell::Cell::new(true);
    let permitted = || {
        #[cfg(target_os = "linux")]
        if continuous.get() && measurement.as_ref().is_some_and(|proof| !proof.current()) {
            continuous.set(false);
        }
        if authorized() && wire::connected(stream) {
            Ok(())
        } else {
            Err(Fault::CommandFailed)
        }
    };
    let report = executor.run_while(plan, deadline, permitted);
    if let Some(failure) = report.failed {
        return failed(failure.fault);
    }
    #[cfg(target_os = "linux")]
    let volumes = {
        let observed = permitted().is_ok() && continuous.get();
        measurement
            .filter(|_| observed)
            .and_then(measure::Measurement::count)
    };
    #[cfg(not(target_os = "linux"))]
    let volumes = None;
    Reply::Removed {
        removed: counted(removal, inventory, plan, (report.attempts.len(), volumes)),
    }
}

#[cfg(target_os = "linux")]
fn measurement(
    ready: &Ready,
    removal: &Removal,
    inventory: &Inventory,
    deadline: Instant,
) -> Option<measure::Measurement> {
    if !removal.volumes {
        return None;
    }
    let project = project_of(&removal.application);
    measure::Measurement::start(ready, (&project, inventory), deadline)
}

/// The plan of the facts of now, with the engine objects of the project that it removes.
fn planned(
    ready: &Ready,
    executor: &Executor<'_>,
    removal: &Removal,
    deadline: Instant,
) -> Result<(Plan, Inventory), Reply> {
    let paths = ready.paths();
    let project = project_of(&removal.application);
    let observed = || -> Result<_, Fault> {
        Ok((
            observe::machine(paths, deadline)?,
            records::read(executor.store(), paths, &removal.application)?,
            of_the_project(paths, &project, deadline)?,
        ))
    };
    let (machine, records, inventory) = observed().map_err(failed)?;
    let facts = Facts {
        settings: ready.settings(),
        paths,
        inventory: &inventory,
        records: &records,
        pair: PairFile::Missing,
        machine: &machine,
        busy: false,
    };
    let plan = removal::removed(removal, &facts).map_err(refused)?;
    Ok((plan, inventory))
}

/// The containers, networks and volumes with the label of the project.
fn of_the_project(paths: &Paths, project: &str, deadline: Instant) -> Result<Inventory, Fault> {
    let owned = || Some(project.to_owned());
    let mut inventory = observe::inventory(paths, project, deadline)?;
    inventory.networks = names(paths, "network", project, deadline)?
        .into_iter()
        .map(|name| Network {
            name,
            project: owned(),
            used: false,
            of_the_engine: false,
        })
        .collect();
    inventory.volumes = names(paths, "volume", project, deadline)?
        .into_iter()
        .map(|name| Volume {
            name,
            project: owned(),
        })
        .collect();
    Ok(inventory)
}

fn names(
    paths: &Paths,
    kind: &str,
    project: &str,
    deadline: Instant,
) -> Result<Vec<String>, Fault> {
    let filter = format!("label=com.docker.compose.project={project}");
    let command = paths.docker(
        &[kind, "ls", "--filter", &filter, "--format", "{{.Name}}"],
        &[],
    );
    check_socket(paths)?;
    let output = process::capture_bounded(paths, &command, deadline, NAMES * 256)?;
    let invalid = || Fault::Process(io::ErrorKind::InvalidData);
    let text = std::str::from_utf8(&output).map_err(|_| invalid())?;
    text.lines()
        .map(|name| {
            is_engine_name(name)
                .then(|| name.to_owned())
                .ok_or_else(invalid)
        })
        .collect()
}

/// What a removal that did not fail took away. The engine does not say the bytes of these
/// commands, so each is 0. An image goes with each of its attempts that did not fail.
fn counted(
    removal: &Removal,
    inventory: &Inventory,
    plan: &Plan,
    (failed, volumes): (usize, Option<u64>),
) -> Removed {
    let count = |count: usize| Count {
        count: u64::try_from(count).unwrap_or(u64::MAX),
        bytes: 0,
    };
    let images = plan
        .steps
        .iter()
        .filter(|step| matches!(step, Step::Attempt(_)))
        .count();
    Removed {
        containers: count(inventory.containers.len()),
        networks: count(inventory.networks.len()),
        volumes: volumes
            .filter(|_| removal.volumes)
            .map(|count| Count { count, bytes: 0 }),
        images: removal.images.then(|| count(images.saturating_sub(failed))),
    }
}

#[cfg(test)]
mod tests {
    use super::{Count, Inventory, Network, Plan, Removal, Step, Volume, counted};

    fn named(name: &str) -> Network {
        Network {
            name: name.into(),
            project: Some("p".into()),
            used: false,
            of_the_engine: false,
        }
    }

    #[test]
    fn h6_a_removal_counts_only_what_the_item_named_and_what_did_not_fail() {
        let inventory = Inventory {
            networks: vec![named("p_default"), named("p_back")],
            volumes: vec![Volume {
                name: "p_data".into(),
                project: Some("p".into()),
            }],
            ..Inventory::default()
        };
        let image = || {
            Step::Attempt(crate::Command {
                program: "/usr/bin/docker".into(),
                arguments: vec!["image".into(), "rm".into()],
                environment: Vec::new(),
                folder: None,
            })
        };
        let plan = Plan {
            steps: vec![image(), image(), image()],
        };
        let removal = |volumes, images| Removal {
            application: "a".into(),
            volumes,
            images,
        };
        let one = counted(&removal(false, false), &inventory, &plan, (0, Some(1)));
        assert_eq!(one.networks, Count { count: 2, bytes: 0 });
        assert_eq!((one.volumes, one.images), (None, None));
        let unavailable = counted(&removal(true, true), &inventory, &plan, (1, None));
        assert!(unavailable.volumes.is_none());
        let all = counted(&removal(true, true), &inventory, &plan, (1, Some(0)));
        assert_eq!(all.volumes, Some(Count { count: 0, bytes: 0 }));
        assert_eq!(all.images, Some(Count { count: 2, bytes: 0 }));
    }
}
