//! Observe a started project after handing back the mutation lock.
use std::{
    os::unix::net::UnixStream,
    thread,
    time::{Duration, Instant},
};

use crate::Paths;
use anima_applications_wire::reliability::held;
use anima_applications_wire::{Health, Reply};

use super::{
    observe::{self, ProjectContainer},
    wire,
};

/// Tell the daemon that the wait began, then wait for the health of `services` (HOST-033).
pub(in crate::control) fn waited(
    (paths, stream): (&Paths, &mut UnixStream),
    (services, project, folder): (&[String], &str, &str),
    deadline: Instant,
    authorized: impl Fn() -> bool,
) -> Health {
    if wire::send(stream, &Reply::CheckingHealth).is_err() {
        return held(Health::NotWaited);
    }
    // A cancel that came after `starting` is read and dropped (K10 Section 6.4.6).
    wait(paths, (project, folder, services), deadline, || {
        authorized() && wire::peer(stream) != wire::Peer::Closed
    })
}

/// The wait for health of an adopted project, for the services that its containers in the
/// recorded folder have after the command (K10 Section 6.4.7).
pub(in crate::control) fn adopted(
    (paths, stream): (&Paths, &mut UnixStream),
    (project, folder): (&str, &str),
    deadline: Instant,
    authorized: impl Fn() -> bool,
) -> Reply {
    if wire::send(stream, &Reply::CheckingHealth).is_err() {
        return Reply::Applied {
            health: held(Health::NotWaited),
        };
    }
    let mut services: Vec<String> = observe::containers(paths, project, deadline)
        .unwrap_or_default()
        .into_iter()
        .filter(|container| container.folder == folder)
        .map(|container| container.service)
        .collect();
    services.sort();
    services.dedup();
    let health = wait(paths, (project, folder, &services), deadline, || {
        authorized() && wire::connected(stream)
    });
    Reply::Applied { health }
}

fn wait(
    paths: &Paths,
    (project, folder, services): (&str, &str, &[String]),
    deadline: Instant,
    continue_waiting: impl Fn() -> bool,
) -> Health {
    if services.is_empty() {
        return held(Health::NotWaited);
    }
    loop {
        if Instant::now() >= deadline || !continue_waiting() {
            return held(Health::NotWaited);
        }
        let Ok(containers) = observe::containers(paths, project, deadline) else {
            return held(Health::NotWaited);
        };
        let names = services.iter().map(String::as_str);
        if let Some(health) = state(&containers, folder, names) {
            return health;
        }
        thread::sleep(
            deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(1)),
        );
    }
}

pub(super) fn state<'a>(
    containers: &[ProjectContainer],
    folder: &str,
    services: impl Iterator<Item = &'a str>,
) -> Option<Health> {
    let mut checked = false;
    let mut waiting = false;
    for name in services {
        let mut targets = containers
            .iter()
            .filter(|one| one.service == name && one.folder == folder);
        let Some(first) = targets.next() else {
            return Some(held(Health::Unhealthy));
        };
        for container in std::iter::once(first).chain(targets) {
            if !container.running {
                return Some(held(Health::Unhealthy));
            }
            match container.health.as_deref() {
                None => (),
                Some("healthy") => checked = true,
                Some("starting") => waiting = true,
                Some("unhealthy") => return Some(held(Health::Unhealthy)),
                Some(_) => return Some(held(Health::NotWaited)),
            }
        }
    }
    if waiting {
        None
    } else if checked {
        Some(held(Health::Healthy))
    } else {
        Some(held(Health::NoCheck))
    }
}
