//! H68, separate observations for one exact machine. No operation here changes a host.

pub(crate) mod setup;
mod version;

use graphql_client::GraphQLQuery;
use serde::Serialize;

use crate::containers::apply;
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::hub::{Hub, scalars::DateTime};
use crate::output::{Output, Table};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness_device.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct HostingReadinessDevice;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness_docker.graphql",
    variables_derives = "Debug"
)]
struct HostingReadinessDocker;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness_tools.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct HostingReadinessTools;

use hosting_readiness_device::{
    HostingReadinessDeviceDevice, HostingReadinessDeviceDeviceWork, OperatingSystem, Status,
};
use hosting_readiness_tools::{HostingReadinessToolsCapabilities, NotUsableReason};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The exact machine ID or name.
    device: String,
}

impl Args {
    /// Show the existing monitored, SSH, Docker and Compose target observations.
    ///
    /// # Errors
    /// The target did not resolve or its device record could not be read.
    pub async fn run(self, hub: &Hub, output: &Output) -> Result<(), Failure> {
        let answer = read(hub, &self.device).await?;
        output.data(&answer, table)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readiness {
    device_id: String,
    name: String,
    /// The operating system of the Hub's device record. K1 gives no operating system of the
    /// machine's work claim (H227).
    os: OperatingSystem,
    device_status: Status,
    metrics_stale: bool,
    ssh: Ssh,
    work: Option<HostingReadinessDeviceDeviceWork>,
    docker: Observation<usize>,
    compose_advertisement: Observation<bool>,
    daemon_tools: Observation<ToolReport>,
    daemon_version: Observation<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ssh {
    enabled: bool,
    credential_stored: bool,
    accepted_host_key: bool,
}

impl Ssh {
    pub(crate) const fn block_code(&self) -> Option<&'static str> {
        if !self.enabled {
            Some("SSH_DISABLED")
        } else if !self.credential_stored {
            Some("SSH_CREDENTIAL_MISSING")
        } else if !self.accepted_host_key {
            Some("SSH_HOST_KEY_NOT_ACCEPTED")
        } else {
            None
        }
    }

    pub(crate) const fn blocked(&self) -> Option<&'static str> {
        if !self.enabled {
            Some("SSH is turned off for this device.")
        } else if !self.credential_stored {
            Some("Anima holds no SSH credential for this device.")
        } else if !self.accepted_host_key {
            Some("Anima has no accepted SSH host key for this device.")
        } else {
            None
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Observation<T> {
    Observed { value: T },
    NotReported,
    NotChecked { reason: &'static str },
    Unavailable { code: &'static str, reason: String },
}

impl<T> Observation<T> {
    fn show(&self, observed: impl FnOnce(&T) -> String) -> String {
        match self {
            Self::Observed { value } => observed(value),
            Self::NotReported => "No report".into(),
            Self::NotChecked { reason } => (*reason).into(),
            Self::Unavailable { code, reason } => format!("{code} · {reason}"),
        }
    }
}

impl<T> From<Result<T, Failure>> for Observation<T> {
    fn from(value: Result<T, Failure>) -> Self {
        match value {
            Ok(value) => Self::Observed { value },
            Err(error) => Self::Unavailable {
                code: error.code(),
                reason: error.to_string(),
            },
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolReport {
    found_at: DateTime,
    tools: Vec<Tool>,
}

#[derive(Debug, Serialize)]
struct Tool {
    name: String,
    usable: bool,
    version: Option<String>,
    reason: Option<NotUsableReason>,
}

pub(crate) async fn read_device(
    hub: &Hub,
    target: &str,
) -> Result<(HostingReadinessDeviceDevice, Ssh), Failure> {
    let id = resolve(hub, target).await?;
    let id = uuid::Uuid::parse_str(&id).map_or(id, |uuid| uuid.to_string());
    let answer = hub
        .run::<HostingReadinessDevice>(hosting_readiness_device::Variables { id: id.clone() })
        .await?;
    let device = answer
        .device
        .filter(|device| device.id == id)
        .ok_or_else(|| Failure::NotFound {
            message: "No machine matches this target.".into(),
            hint: None,
        })?;
    let ssh = Ssh {
        enabled: device.ssh.enabled,
        credential_stored: device.ssh.credential_stored,
        accepted_host_key: device.ssh.host_key.is_some(),
    };
    Ok((device, ssh))
}

/// Read the selected device and independently preserve each secondary result.
///
/// # Errors
/// The target is ambiguous or missing, or the device lookup itself did not answer.
pub async fn read(hub: &Hub, target: &str) -> Result<Readiness, Failure> {
    let (device, ssh) = read_device(hub, target).await?;
    let (docker, compose_advertisement, daemon_tools, daemon_version) = tokio::join!(
        docker(hub, &device.id, &ssh),
        compose_advertisement(hub, &device.id),
        daemon_tools(hub, &device.id),
        version::read(hub, &device.id),
    );
    Ok(Readiness {
        device_id: device.id,
        name: device.name,
        os: device.os,
        device_status: device.status,
        metrics_stale: device.metrics_stale,
        ssh,
        work: device.work,
        docker,
        compose_advertisement,
        daemon_tools,
        daemon_version,
    })
}

async fn docker(hub: &Hub, device_id: &str, ssh: &Ssh) -> Observation<usize> {
    if let Some(reason) = ssh.blocked() {
        return Observation::NotChecked { reason };
    }
    let variables = hosting_readiness_docker::Variables {
        device_id: device_id.to_owned(),
    };
    hub.run::<HostingReadinessDocker>(variables)
        .await
        .map(|result| result.containers.len())
        .map_err(Failure::from)
        .into()
}

async fn compose_advertisement(hub: &Hub, device_id: &str) -> Observation<bool> {
    apply::list_targets(hub)
        .await
        .map(|targets| targets.iter().any(|target| target.id == device_id))
        .into()
}

async fn daemon_tools(hub: &Hub, device_id: &str) -> Observation<ToolReport> {
    let rows = hub
        .run::<HostingReadinessTools>(hosting_readiness_tools::Variables)
        .await
        .map(|result| result.capabilities)
        .map_err(Failure::from);
    match rows.map(|rows| rows.into_iter().find(|row| row.device.id == device_id)) {
        Ok(Some(row)) => Observation::Observed {
            value: tool_report(row),
        },
        Ok(None) => Observation::NotReported,
        Err(error) => Err(error).into(),
    }
}

fn tool_report(row: HostingReadinessToolsCapabilities) -> ToolReport {
    let tools = row
        .tools
        .into_iter()
        .filter(|tool| matches!(tool.name.as_str(), "docker" | "podman" | "proot"))
        .map(|tool| Tool {
            name: tool.name,
            usable: tool.usable,
            version: tool.version,
            reason: tool.reason,
        })
        .collect();
    ToolReport {
        found_at: row.found_at,
        tools,
    }
}

fn table(report: &Readiness) -> Table {
    let mut table = Table::record();
    table.pair("Machine", report.name.as_str());
    table.pair("Machine ID", report.device_id.as_str());
    table.pair(
        "Device status",
        crate::output::text::enum_name(&report.device_status),
    );
    table.pair(
        "Metrics",
        if report.metrics_stale {
            "Stale"
        } else {
            "Not marked stale"
        },
    );
    table.pair(
        "SSH setup",
        report
            .ssh
            .blocked()
            .unwrap_or("SSH enabled with a stored credential and an accepted host key"),
    );
    table.pair(
        "Docker read",
        report
            .docker
            .show(|count| format!("Readable · {count} containers")),
    );
    table.pair(
        "Compose advertisement",
        report.compose_advertisement.show(|present| {
            if *present {
                "Recently advertised · execution is checked by the machine".into()
            } else {
                "No recent advertisement".into()
            }
        }),
    );
    table.pair(
        "Daemon version at last check",
        report.daemon_version.show(Clone::clone),
    );
    table.pair("Daemon probe", report.daemon_tools.show(probe_text));
    if let Some(work) = &report.work {
        table.pair(
            "Work at device",
            if work.on_at_machine { "On" } else { "Off" },
        );
        table.pair("Work in Hub", if work.on_in_hub { "On" } else { "Off" });
        if let Some(until) = &work.held_off_until {
            table.pair("Work hold until", until.as_str());
        }
    }
    table
}

fn probe_text(report: &ToolReport) -> String {
    if report.tools.is_empty() {
        return format!("{} · Neither Docker nor Podman reported", report.found_at);
    }
    let tools = report
        .tools
        .iter()
        .map(|tool| {
            let verdict = if tool.usable { "usable" } else { "unusable" };
            format!("{} {verdict}", tool.name)
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{} · {tools}", report.found_at)
}
