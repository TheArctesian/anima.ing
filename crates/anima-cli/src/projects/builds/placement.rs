//! Inspect or change the build-device pin using an operator session.
use graphql_client::GraphQLQuery;

use crate::{failure::Failure, invocation::Invocation, output::Table};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/projects/builds/placement.graphql",
    response_derives = "Debug, Serialize"
)]
struct ProjectBuildPlacementGet;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/projects/builds/set_pin.graphql",
    response_derives = "Debug, Serialize"
)]
struct ProjectBuildPinSet;

pub(super) async fn show(invocation: &Invocation, project: String) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let result = hub
        .run::<ProjectBuildPlacementGet>(project_build_placement_get::Variables { project })
        .await?;
    invocation
        .output
        .data(&result.project_build_placement, |placement| {
            record(
                placement
                    .pinned
                    .as_ref()
                    .map(|node| label(&node.name, &node.id, &node.target, node.private_checkout)),
                placement
                    .candidates
                    .iter()
                    .map(|node| label(&node.name, &node.id, &node.target, node.private_checkout)),
            )
        })
}

pub(super) async fn set(
    invocation: &Invocation,
    project: String,
    device: Option<String>,
) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let result = hub
        .run::<ProjectBuildPinSet>(project_build_pin_set::Variables { project, device })
        .await?;
    invocation
        .output
        .data(&result.set_project_build_pin, |placement| {
            record(
                placement
                    .pinned
                    .as_ref()
                    .map(|node| label(&node.name, &node.id, &node.target, node.private_checkout)),
                placement
                    .candidates
                    .iter()
                    .map(|node| label(&node.name, &node.id, &node.target, node.private_checkout)),
            )
        })
}

// The read and pin documents generate distinct Rust enums for the same wire values.
fn label(name: &str, id: &str, target: &impl serde::Serialize, private: bool) -> String {
    let value = serde_json::to_value(target).unwrap_or_default();
    let target = match value.as_str() {
        Some("LINUX_X86_64") => "linux-x86_64",
        Some("LINUX_AARCH64") => "linux-aarch64",
        _ => "target unknown",
    };
    let checkout = if private { " · private checkout" } else { "" };
    format!("{name} ({id}) · {target}{checkout}")
}

fn record(pinned: Option<String>, candidates: impl Iterator<Item = String>) -> Table {
    let mut table = Table::record();
    table.pair("Placement", pinned.unwrap_or_else(|| "Automatic".into()));
    let mut candidates = candidates.peekable();
    if candidates.peek().is_none() {
        table.pair("Nodes", "No source build candidates reported");
    }
    for candidate in candidates {
        table.pair("Node", candidate);
    }
    table
}
