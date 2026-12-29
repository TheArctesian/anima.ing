//! What a restart does with each running container (AOS-046): hold the restart, stop it and let
//! its restart policy start it again after the boot, or stop it so that it stays off.
#[cfg(test)]
mod tests;

use crate::{Error, hosting};
use serde::Serialize;
use std::{process::Stdio, time::Duration};
use tokio::{io::AsyncReadExt as _, process::Command};

/// The label by which an owner chooses the strategy of a container.
pub const LABEL: &str = "ing.anima.restart";
pub(crate) const DOCKER: &str = "/run/current-system/sw/bin/docker";
const OUTPUT_LIMIT: usize = 65_536;
const NAME_LIMIT: usize = 48;
const COUNT_LIMIT: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strategy {
    /// The container holds the restart until it stops by itself.
    Hold,
    /// The engine stops it at the shutdown and its restart policy starts it after the boot.
    Restart,
    /// The drain stops it, and its restart policy does not start it again.
    Off,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Workload {
    #[serde(skip)]
    id: String,
    pub name: String,
    pub strategy: Strategy,
}

impl Workload {
    /// The work as "waiting on <job>" shows it.
    #[must_use]
    pub fn job(&self) -> String {
        format!("container {}", self.name)
    }
}

/// The strategy from the owner's label and the restart policy of the engine. A choice that the
/// policy cannot keep (start again with policy `no`, stay off with `always`) holds the restart.
#[must_use]
pub fn strategy(policy: &str, label: &str) -> Strategy {
    let starts_again = matches!(policy, "always" | "unless-stopped");
    match label {
        "" | "restart" if starts_again => Strategy::Restart,
        "off" if policy != "always" => Strategy::Off,
        _ => Strategy::Hold,
    }
}

/// Lines of `docker inspect` with [`FORMAT`]. A line that does not parse holds the restart under a
/// name that says so, because an unknown container is never safe to stop.
fn parse(output: &str) -> Result<Vec<Workload>, Error> {
    let mut workloads = Vec::new();
    for line in output.lines().filter(|line| !line.trim().is_empty()) {
        if workloads.len() >= COUNT_LIMIT {
            return Err(Error::Refused(
                "Too many containers to observe. The restart was deferred.",
            ));
        }
        let fields: Vec<&str> = line.split('\t').collect();
        workloads.push(match fields.as_slice() {
            [id, name, policy, label] if valid_id(id) => Workload {
                id: (*id).to_owned(),
                name: display_name(name),
                strategy: strategy(policy, label),
            },
            _ => Workload {
                id: String::new(),
                name: "that could not be read".into(),
                strategy: Strategy::Hold,
            },
        });
    }
    Ok(workloads)
}

const FORMAT: &str = concat!(
    "{{.Id}}\t{{.Name}}\t{{.HostConfig.RestartPolicy.Name}}\t",
    "{{index .Config.Labels \"ing.anima.restart\"}}"
);

fn valid_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// A container name comes from its owner: keep it short and printable.
fn display_name(name: &str) -> String {
    let name: String = name
        .trim_start_matches('/')
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(NAME_LIMIT)
        .collect();
    if name.is_empty() {
        "unnamed".into()
    } else {
        name
    }
}

/// The running containers of the system engine with their strategy.
///
/// # Errors
/// The engine did not answer in time: its workload state is unknown, so the restart is deferred.
pub async fn running() -> Result<Vec<Workload>, Error> {
    let ids = docker(&["ps", "--quiet", "--no-trunc"]).await?;
    let ids: Vec<&str> = ids
        .lines()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if ids.len() > COUNT_LIMIT || !ids.iter().all(|id| valid_id(id)) {
        return Err(Error::Refused(
            "Docker workload state is unknown. Maintenance was deferred.",
        ));
    }
    let mut args = vec!["inspect", "--format", FORMAT];
    args.extend(ids);
    parse(&docker(&args).await?)
}

/// Stop each container whose strategy is to stay off. The caller holds the maintenance lease.
///
/// # Errors
/// A container did not stop: the restart is deferred.
pub async fn stop_off(workloads: &[Workload]) -> Result<(), Error> {
    for workload in workloads.iter().filter(|w| w.strategy == Strategy::Off) {
        docker(&["stop", "--time", "60", &workload.id]).await?;
    }
    Ok(())
}

async fn docker(args: &[&str]) -> Result<String, Error> {
    let mut child = Command::new(DOCKER)
        .args(["--config", "/etc/anima/docker-client"])
        .args(["--host", &format!("unix://{}", hosting::SYSTEM_SOCKET)])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or(Error::Refused("Docker inventory is unavailable."))?;
    let read = async {
        let mut bytes = Vec::new();
        stdout
            .take(OUTPUT_LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .await?;
        if bytes.len() > OUTPUT_LIMIT || !child.wait().await?.success() {
            return Err(Error::Refused(
                "Docker workload state is unknown. Maintenance was deferred.",
            ));
        }
        String::from_utf8(bytes).map_err(|_| Error::Refused("Docker workload state is invalid."))
    };
    tokio::time::timeout(Duration::from_secs(90), read)
        .await
        .map_err(|_| Error::Refused("Docker did not answer in time. Maintenance was deferred."))?
}
