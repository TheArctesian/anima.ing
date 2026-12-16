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
                placement.pinned.as_ref().map(|node| {
                    Node::new(&node.name, &node.id, &node.target, node.private_checkout)
                }),
                placement.candidates.iter().map(|node| {
                    Node::new(&node.name, &node.id, &node.target, node.private_checkout)
                }),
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
                placement.pinned.as_ref().map(|node| {
                    Node::new(&node.name, &node.id, &node.target, node.private_checkout)
                }),
                placement.candidates.iter().map(|node| {
                    Node::new(&node.name, &node.id, &node.target, node.private_checkout)
                }),
            )
        })
}

struct Node<'a> {
    name: &'a str,
    id: &'a str,
    target: Option<&'static str>,
    private: bool,
}

impl<'a> Node<'a> {
    // The read and pin documents generate distinct enums for the same wire values.
    fn new(name: &'a str, id: &'a str, target: &impl serde::Serialize, private: bool) -> Self {
        let target = match serde_json::to_value(target).unwrap_or_default().as_str() {
            Some("LINUX_X86_64") => Some("linux-x86_64"),
            Some("LINUX_AARCH64") => Some("linux-aarch64"),
            _ => None,
        };
        Self {
            name,
            id,
            target,
            private,
        }
    }

    fn label(&self) -> String {
        let target = self.target.unwrap_or("target unknown");
        let checkout = if self.private {
            " · private checkout"
        } else {
            ""
        };
        format!("{} ({}) · {target}{checkout}", self.name, self.id)
    }
}

fn record<'a>(pinned: Option<Node<'a>>, candidates: impl Iterator<Item = Node<'a>>) -> Table {
    let mut table = Table::record();
    let nodes: Vec<_> = candidates.collect();
    table.pair(
        "Placement",
        pinned
            .as_ref()
            .map(Node::label)
            .unwrap_or_else(|| "Automatic".into()),
    );
    if let Some(pin) = pinned {
        if let Some(target) = pin.target.filter(|_| {
            nodes
                .iter()
                .any(|n| n.id == pin.id && n.target == pin.target && n.private == pin.private)
        }) {
            table.pair(
                "Build target",
                format!("Use --target {target} with this pin"),
            );
            if !pin.private {
                table.pair(
                    "Private builds",
                    "Choose a pin with private checkout support",
                );
            }
        } else {
            table.pair(
                "Build target",
                "Cannot confirm the pin. Refresh placement or review the pin.",
            );
        }
    } else {
        for target in ["linux-x86_64", "linux-aarch64"] {
            let count = nodes.iter().filter(|n| n.target == Some(target)).count();
            let summary = match count {
                0 => "No matching nodes reported".to_owned(),
                1 => "1 matching node reported".to_owned(),
                _ => format!("{count} matching nodes reported"),
            };
            table.pair(target, summary);
        }
        table.pair(
            "Private builds",
            "Pin a node with private checkout support first",
        );
    }
    if nodes.is_empty() {
        table.pair("Nodes", "No source build candidates reported");
    }
    for candidate in nodes {
        table.pair("Node", candidate.label());
    }
    table.pair("Capacity", "Checked at assignment");
    table
}
