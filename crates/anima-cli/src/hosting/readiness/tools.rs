//! The daemon tool probe of one machine: its row of the Hub's tool inventory (CAP-020 to
//! CAP-028), with only the container runtimes that Hosting reads.

use graphql_client::GraphQLQuery;
use serde::Serialize;

use super::Observation;
use crate::failure::Failure;
use crate::hub::{Hub, scalars::DateTime};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness/tools.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct HostingReadinessTools;

use hosting_readiness_tools::{HostingReadinessToolsCapabilities, NotUsableReason};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ToolReport {
    found_at: DateTime,
    /// The operating system that the daemon reported with its inventory: macos, linux, windows
    /// or android. The same build of the daemon sends its work claims (H227).
    os: String,
    tools: Vec<Tool>,
}

#[derive(Debug, Serialize)]
struct Tool {
    name: String,
    usable: bool,
    version: Option<String>,
    reason: Option<NotUsableReason>,
}

impl ToolReport {
    pub(super) fn os(&self) -> &str {
        &self.os
    }

    /// The table text: the report time and each runtime with its verdict.
    pub(super) fn text(&self) -> String {
        if self.tools.is_empty() {
            return format!("{} · Neither Docker nor Podman reported", self.found_at);
        }
        let tools = self
            .tools
            .iter()
            .map(|tool| {
                let verdict = if tool.usable { "usable" } else { "unusable" };
                format!("{} {verdict}", tool.name)
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} · {tools}", self.found_at)
    }
}

/// The row of `device_id`; a device whose daemon sent no inventory is not reported.
pub(super) async fn read(hub: &Hub, device_id: &str) -> Observation<ToolReport> {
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
        os: row.os,
        tools,
    }
}
