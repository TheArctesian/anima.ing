//! Operator and machine-owner guidance using the ordinary Hosting inventory.

use serde::Serialize;

use super::{Observation, OperatingSystem, Readiness};
use crate::{
    failure::Failure,
    hub::Hub,
    output::{Output, Table},
};

#[derive(Debug, clap::Args)]
pub struct SetupArgs {
    /// The exact machine ID or name.
    device: String,
}

impl SetupArgs {
    /// Shows the current setup observations and the existing places to act.
    ///
    /// # Errors
    /// The machine could not be resolved or read.
    pub async fn run(self, hub: &Hub, output: &Output) -> Result<(), Failure> {
        let guide = guide(hub, &self.device).await?;
        output.data(&guide, table)
    }
}

/// The Hub keeps the container work of a claim only when the claim is from Linux or macOS
/// (`can_take` in the Hub; H62).
const HOSTING_LIMIT: &str = "Hosting takes container work only from Linux machines and Macs now.";

/// The operating system that decides the Compose step of the machine owner (H227).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KnownOs {
    Hosts,
    NeverHosts,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Issue {
    SshDisabled,
    SshCredentialMissing,
    SshHostKeyUnaccepted,
    DockerUnavailable,
    ComposeNotAdvertised,
    WorkOffInHub,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Owner {
    HubOperator,
    MachineOwner,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    issue: Issue,
    owner: Owner,
    action: &'static str,
    path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Guide {
    machine: Readiness,
    steps: Vec<Step>,
    /// The limit of Hosting: in place of the machine owner's Compose step when the known
    /// operating system never hosts, and beside it when the operating system is unknown.
    hosting_limit: Option<&'static str>,
}

/// Reads and interprets only the exact device's existing ordinary observations.
///
/// # Errors
/// The device could not be resolved or read.
pub(crate) async fn guide(hub: &Hub, device: &str) -> Result<Guide, Failure> {
    let machine = super::read(hub, device).await?;
    let steps = steps(&machine);
    let hosting_limit = hosting_limit(&machine, &steps);
    Ok(Guide {
        machine,
        steps,
        hosting_limit,
    })
}

/// K10 gives container work under the machine's applications switch, not its build and runner
/// switch, so `work.onAtMachine` is no Hosting step. The Hub's own switch withholds the Compose
/// advertisement, so the machine owner has a step only while that switch is on. That switch,
/// **Takes work**, is on the **Work** card of the device's Overview tab. It does not hold back
/// `container_action` with `stop` (K10 Section 7; H225). The Hub keeps container
/// work only from Linux and macOS, so the owner of another machine has no Compose step (H227, H62).
fn steps(machine: &Readiness) -> Vec<Step> {
    let mut steps: Vec<_> = connection_step(machine).into_iter().collect();
    if machine.work.as_ref().is_some_and(|work| !work.on_in_hub) {
        steps.push(Step {
            issue: Issue::WorkOffInHub,
            owner: Owner::HubOperator,
            action: "Review the Hub's work setting for this device. While it is off, the Hub lists no Compose advertisement for this machine. The Hub's work setting does not hold back a stop of one container.",
            path: Some(format!("/devices/{}#overview-work", machine.device_id)),
        });
    } else if known_os(machine) != KnownOs::NeverHosts
        && matches!(
            machine.compose_advertisement,
            Observation::Observed { value: false }
        )
    {
        steps.push(Step {
            issue: Issue::ComposeNotAdvertised,
            owner: Owner::MachineOwner,
            action: "Check Hosting and the applications program on this machine.",
            path: None,
        });
    }
    steps
}

/// The Hub keeps container work by the operating system of the claim, which K1 does not give.
/// The daemon reports its tool inventory from the same build as its claims, so that row comes
/// first. Without it (none sent, or the read refused), the Hub's device record counts. Its
/// default Other, which is never set from a claim, and a value that this build does not know
/// leave the system unknown.
fn known_os(machine: &Readiness) -> KnownOs {
    if let Observation::Observed { value } = &machine.daemon_tools {
        return match value.os() {
            "linux" | "macos" => KnownOs::Hosts,
            "windows" | "android" => KnownOs::NeverHosts,
            _ => KnownOs::Unknown,
        };
    }
    match machine.os {
        OperatingSystem::LINUX | OperatingSystem::MACOS => KnownOs::Hosts,
        OperatingSystem::WINDOWS | OperatingSystem::IPADOS | OperatingSystem::ANDROID => {
            KnownOs::NeverHosts
        }
        OperatingSystem::OTHER | OperatingSystem::Other(_) => KnownOs::Unknown,
    }
}

/// A machine on the Compose list claimed container work in the last 30 s (`save_said` in the Hub),
/// so it has no limit. With an unknown operating system, the limit is a note beside the step.
fn hosting_limit(machine: &Readiness, steps: &[Step]) -> Option<&'static str> {
    let shown = match known_os(machine) {
        KnownOs::Hosts => false,
        KnownOs::Unknown => steps
            .iter()
            .any(|step| step.issue == Issue::ComposeNotAdvertised),
        KnownOs::NeverHosts => !matches!(
            machine.compose_advertisement,
            Observation::Observed { value: true }
        ),
    };
    shown.then_some(HOSTING_LIMIT)
}

fn connection_step(machine: &Readiness) -> Option<Step> {
    let ssh = || format!("/devices/{}?tab=settings&section=ssh", machine.device_id);
    let connection_check = || format!("/devices/{}?tab=settings&section=test", machine.device_id);
    if !machine.ssh.enabled {
        Some(Step {
            issue: Issue::SshDisabled,
            owner: Owner::HubOperator,
            action: "Review whether to enable SSH for this device.",
            path: Some(ssh()),
        })
    } else if !machine.ssh.credential_stored {
        Some(Step {
            issue: Issue::SshCredentialMissing,
            owner: Owner::HubOperator,
            action: "Enter the credential in this device's SSH settings.",
            path: Some(ssh()),
        })
    } else if !machine.ssh.accepted_host_key {
        Some(Step {
            issue: Issue::SshHostKeyUnaccepted,
            owner: Owner::HubOperator,
            action: "Verify the device's host key before accepting it in SSH settings.",
            path: Some(ssh()),
        })
    } else if matches!(machine.docker, Observation::Unavailable { .. }) {
        Some(Step {
            issue: Issue::DockerUnavailable,
            owner: Owner::HubOperator,
            action: "Check the device connection first, then ask its owner to verify Docker access.",
            path: Some(connection_check()),
        })
    } else {
        None
    }
}

fn table(guide: &Guide) -> Table {
    let mut table = Table::record();
    table.pair(
        "Machine",
        format!("{} ({})", guide.machine.name, guide.machine.device_id),
    );
    if guide.steps.is_empty() {
        table.pair(
            "Setup",
            "No setup action was identified in the available observations.",
        );
    }
    for step in &guide.steps {
        let owner = match step.owner {
            Owner::HubOperator => "Hub operator",
            Owner::MachineOwner => "Machine owner",
        };
        table.pair(owner, step.action);
        if let Some(path) = &step.path {
            table.pair("Open", path.as_str());
        }
    }
    if let Some(limit) = guide.hosting_limit {
        table.pair("Limit", limit);
    }
    table.pair(
        "Verify",
        "Read setup again after an operator or machine owner acts.",
    );
    table
}
