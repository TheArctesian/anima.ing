use std::{
    io::{self, Read},
    os::{fd::OwnedFd, unix::net::UnixStream},
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    process::{Pid, PidfdFlags, pidfd_open},
};
use serde::Deserialize;
use zeroize::Zeroizing;

mod http;
#[cfg(test)]
mod tests;
use http::request;

use super::super::docker_peer::Engine;
use crate::{Container, forms::is_lower_hex};

const SNAPSHOT: u64 = 256 * 1024;
const WAIT: Duration = Duration::from_millis(250);

#[derive(Deserialize)]
struct Inspect {
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "State")]
    state: State,
    #[serde(rename = "Config")]
    config: Config,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    running: bool,
    pid: i32,
    started_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Config {
    tty: bool,
    labels: Option<Labels>,
}

#[derive(Deserialize)]
struct Labels {
    #[serde(rename = "com.docker.compose.project")]
    project: Option<String>,
}

#[derive(Eq, PartialEq)]
struct Identity {
    pid: i32,
    started_at: String,
    name: String,
    project: Option<String>,
    tty: bool,
}

pub(super) struct Target {
    container: Container,
    identity: Identity,
}

pub(super) struct Pinned {
    identity: Identity,
    process: OwnedFd,
}

pub(super) fn inspect(stream: UnixStream, id: &str, deadline: Instant) -> Option<Target> {
    if !is_lower_hex(id, 64) {
        return None;
    }
    let until = Instant::now().checked_add(WAIT)?.min(deadline);
    let mut body = request(stream, &format!("/containers/{id}/json"), move || {
        Instant::now() < until
    })
    .ok()?;
    let mut snapshot = Zeroizing::new(Vec::new());
    body.by_ref()
        .take(SNAPSHOT + 1)
        .read_to_end(&mut snapshot)
        .ok()?;
    if snapshot.len() as u64 > SNAPSHOT {
        return None;
    }
    let parsed: Inspect = serde_json::from_slice(&snapshot).ok()?;
    let name = parsed.name.strip_prefix('/')?.to_owned();
    let project = parsed.config.labels.and_then(|labels| labels.project);
    if parsed.id != id
        || !parsed.state.running
        || parsed.state.pid <= 1
        || !(1..=64).contains(&parsed.state.started_at.len())
    {
        return None;
    }
    Some(Target {
        container: Container {
            id: parsed.id,
            name: name.clone(),
            project: project.clone(),
            folder: None,
            running: true,
            restarts: false,
        },
        identity: Identity {
            pid: parsed.state.pid,
            started_at: parsed.state.started_at,
            name,
            project,
            tty: parsed.config.tty,
        },
    })
}

impl Target {
    pub(super) fn container(&self) -> &Container {
        &self.container
    }
    pub(super) const fn tty(&self) -> bool {
        self.identity.tty
    }

    pub(super) fn pin(
        &self,
        (engine, path): (&Engine, &str),
        (id, deadline): (&str, Instant),
    ) -> Option<Pinned> {
        let process = pidfd_open(Pid::from_raw(self.identity.pid)?, PidfdFlags::empty()).ok()?;
        let (peer, socket) = Engine::open(path)?;
        if !engine.same_live_peer(&peer) {
            return None;
        }
        let confirmed = inspect(socket, id, deadline)?;
        let candidate = Pinned {
            identity: confirmed.identity,
            process,
        };
        (candidate.identity == self.identity && candidate.alive() && engine.same_live_peer(&peer))
            .then_some(candidate)
    }
}

impl Pinned {
    pub(super) fn current(
        &self,
        (engine, path): (&Engine, &str),
        (id, deadline): (&str, Instant),
    ) -> bool {
        if !self.alive() || !engine.current() {
            return false;
        }
        let Some((peer, socket)) = Engine::open(path) else {
            return false;
        };
        engine.same_live_peer(&peer)
            && inspect(socket, id, deadline).is_some_and(|target| target.identity == self.identity)
            && self.alive()
            && engine.same_live_peer(&peer)
    }

    pub(super) fn alive(&self) -> bool {
        let mut fds = [PollFd::new(&self.process, PollFlags::IN)];
        matches!(
            poll(
                &mut fds,
                Some(&Timespec {
                    tv_sec: 0,
                    tv_nsec: 0
                })
            ),
            Ok(0)
        )
    }
}

pub(super) fn stream(
    stream: UnixStream,
    (id, tail): (&str, u64),
    current: impl FnMut() -> bool,
) -> io::Result<impl Read> {
    if !is_lower_hex(id, 64) || tail > 1_000 {
        return Err(invalid());
    }
    request(
        stream,
        &format!("/containers/{id}/logs?follow=1&stdout=1&stderr=1&tail={tail}"),
        current,
    )
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
