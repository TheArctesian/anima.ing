//! Docker container check (D-3, CHK-012); the result holds only fixed words, never output (LOG-007).

use serde::Deserialize;

use super::{
    outcome::{Failure, ProbeResult},
    ssh::readable,
};
use crate::fleet::{
    devices::Device,
    ssh::{self, CommandOutput, FixedCommand},
};

/// Static text only: the container name is never part of the command.
pub(in crate::fleet::checks) fn command(device: &Device) -> FixedCommand {
    ssh::docker::inventory(device, "containers")
        .arg("ps")
        .arg("-a")
        .arg("--no-trunc")
        .arg("--format")
        .arg("'{{json .}}'")
}

/// Docker writes `Names` and puts each label in `Labels`; the inventory of Anima OS writes `names`
/// and gives the Compose labels their own fields (H348, H352).
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Line {
    #[serde(default, alias = "names")]
    names: String,
    #[serde(default, alias = "state")]
    state: String,
    #[serde(default, alias = "status")]
    status: String,
    #[serde(default)]
    labels: String,
    #[serde(default, alias = "project")]
    project: String,
    #[serde(default, alias = "service")]
    service: String,
    /// The services that this container waited for, each `<service>:<condition>:<restart>`.
    #[serde(default, alias = "waits")]
    waits: String,
}

impl Line {
    fn project(&self) -> &str {
        one(&self.project, &self.labels, "com.docker.compose.project")
    }

    fn service(&self) -> &str {
        one(&self.service, &self.labels, "com.docker.compose.service")
    }

    fn waits_for_the_end_of(&self, service: &str) -> bool {
        let waits = if self.waits.is_empty() {
            label(&self.labels, "com.docker.compose.depends_on")
        } else {
            self.waits.split(',').collect()
        };
        waits.iter().any(|wait| {
            let mut parts = wait.split(':');
            parts.next() == Some(service) && parts.next() == Some("service_completed_successfully")
        })
    }
}

fn one<'a>(field: &'a str, labels: &'a str, key: &str) -> &'a str {
    if field.is_empty() {
        label(labels, key).first().copied().unwrap_or_default()
    } else {
        field
    }
}

/// The parts of one value in Docker's `key=value,key=value`, where a value can hold commas.
fn label<'a>(labels: &'a str, key: &str) -> Vec<&'a str> {
    let mut parts = labels
        .split(',')
        .skip_while(|part| part.split_once('=').is_none_or(|(name, _)| name != key));
    let first = parts.next().and_then(|part| part.split_once('='));
    first
        .map(|(_, value)| value)
        .into_iter()
        .chain(parts.take_while(|part| !part.contains('=')))
        .collect()
}

/// Whether the container ended with success and a service of its Compose project waits for that end.
/// The exit code alone does not show it: a server that a person stops also exits with 0.
fn finished_its_work(line: &Line, all: &[Line]) -> bool {
    let (project, service) = (line.project(), line.service());
    line.state == "exited"
        && line.status.starts_with("Exited (0)")
        && !project.is_empty()
        && !service.is_empty()
        && all
            .iter()
            .any(|other| other.project() == project && other.waits_for_the_end_of(service))
}

fn judge(line: &Line) -> ProbeResult {
    if line.state != "running" {
        let class = match line.state.as_str() {
            "exited" => "exited",
            "restarting" => "restarting",
            "paused" => "paused",
            "created" => "created but not started",
            "removing" => "being removed",
            "dead" => "dead",
            _ => "not running",
        };
        return ProbeResult::failed(&Failure::ContainerState(class));
    }
    if line.status.contains("(unhealthy)") {
        ProbeResult::failed(&Failure::ContainerState("running but unhealthy"))
    } else if line.status.contains("(health: starting)") {
        ProbeResult::starting(&Failure::ContainerStarting)
    } else {
        ProbeResult::up_unmeasured()
    }
}

/// A line that is not JSON is skipped, and makes the output unreadable only when no line matched.
pub(in crate::fleet::checks) fn read(output: &CommandOutput, name: &str) -> ProbeResult {
    let text = match readable(output) {
        Ok(text) => text,
        Err(failure) => return ProbeResult::failed(&failure),
    };
    let mut skipped = false;
    let mut lines = Vec::new();
    for text_line in text.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Line>(text_line) {
            Ok(line) => lines.push(line),
            Err(_) => skipped = true,
        }
    }
    let named = |line: &&Line| line.names.split(',').any(|each| each == name);
    match lines.iter().find(named) {
        Some(line) if finished_its_work(line, &lines) => ProbeResult::up_unmeasured(),
        Some(line) => judge(line),
        None if skipped => ProbeResult::failed(&Failure::OutputUnreadable),
        None => ProbeResult::failed(&Failure::ContainerNotFound),
    }
}
