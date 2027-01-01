//! The H63 discovery baseline. Runtime evidence lives in the container and client suites.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::json;

use super::{root_fields, used_fields};
use crate::kit::Anima;
use crate::mcp::session::{Desk, LOGIN_TOKEN, hub};

const INVENTORY: &str = include_str!("hosting.json");
const NAMESPACES: &[&str] = &[
    "adopted",
    "application",
    "backup",
    "capability",
    "catalogue",
    "compose",
    "compute",
    "container",
    "containers",
    "device",
    "devices",
    "dns",
    "domain",
    "fleet",
    "hosting",
    "model",
    "route",
    "volume",
];

#[derive(Deserialize)]
struct Operations {
    task: String,
    hub: Vec<String>,
    cli: Vec<String>,
    mcp: Vec<String>,
}

#[derive(Deserialize)]
struct Workflow {
    #[serde(flatten)]
    operations: Operations,
}

#[derive(Deserialize)]
struct Exclusions {
    hub: BTreeMap<String, String>,
    cli: BTreeMap<String, String>,
    mcp: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Inventory {
    workflows: Vec<Workflow>,
    pending: Vec<Operations>,
    shared_exclusions: Exclusions,
}

fn inventory() -> Inventory {
    serde_json::from_str(INVENTORY).expect("an H63 inventory")
}

impl Inventory {
    fn active<'a>(&'a self, roots: &'a BTreeSet<String>) -> impl Iterator<Item = &'a Operations> {
        self.workflows
            .iter()
            .map(|record| &record.operations)
            .chain(
                self.pending
                    .iter()
                    .filter(|record| record.hub.iter().any(|field| roots.contains(field))),
            )
    }
}

fn check_both_ways(
    surface: &str,
    expected: &BTreeMap<&str, BTreeSet<&str>>,
    actual: &BTreeSet<String>,
    exclusions: &BTreeMap<String, String>,
) {
    for (name, tasks) in expected {
        assert!(
            actual.contains(*name),
            "{tasks:?}: missing {surface} {name}"
        );
        assert!(
            !exclusions.contains_key(*name),
            "{tasks:?}: {name} is also excluded"
        );
    }
    for (name, reason) in exclusions {
        assert!(
            !reason.trim().is_empty(),
            "{name} needs an exclusion reason"
        );
        assert!(actual.contains(name), "stale {surface} exclusion: {name}");
    }
    let unmapped: Vec<_> = actual
        .iter()
        .filter(|name| !expected.contains_key(name.as_str()) && !exclusions.contains_key(*name))
        .collect();
    assert!(
        unmapped.is_empty(),
        "{surface} without an H number or reviewed exclusion: {unmapped:?}"
    );
}

fn expected<'a>(
    active: impl Iterator<Item = &'a Operations>,
    fields: impl Fn(&Operations) -> &[String],
) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut operations = BTreeMap::<_, BTreeSet<_>>::new();
    for record in active {
        for name in fields(record) {
            operations
                .entry(name.as_str())
                .or_default()
                .insert(record.task.as_str());
        }
    }
    operations
}

#[test]
fn h63_hosting_hub_roots_have_workflow_owners() {
    let inventory = inventory();
    let roots = root_fields();
    let expected = expected(inventory.active(&roots), |record| &record.hub);
    let files = used_fields();
    let actual = roots
        .iter()
        .filter(|root| {
            hosting_root(root)
                || expected.contains_key(root.as_str())
                || files.get(*root).is_some_and(|paths| {
                    paths.iter().any(|path| {
                        ["catalogue/", "compute/", "containers/", "model_", "routes/"]
                            .iter()
                            .any(|domain| path.starts_with(domain))
                    })
                })
        })
        .cloned()
        .collect();
    check_both_ways(
        "K1 root",
        &expected,
        &actual,
        &inventory.shared_exclusions.hub,
    );
}

fn hosting_root(root: &str) -> bool {
    let (_, name) = root.split_once('.').expect("root kind and name");
    [
        "adopted",
        "application",
        "backup",
        "catalogue",
        "compose",
        "container",
        "deviceThreshold",
        "approveDeviceThreshold",
        "prepareDeviceThreshold",
        "dockerPrune",
        "domain",
        "hosting",
        "libraryModel",
        "model",
        "queueAdopted",
        "queueApplication",
        "queueContainer",
        "queueDocker",
        "volume",
    ]
    .iter()
    .any(|word| name.starts_with(word))
}

#[tokio::test]
async fn h63_hosting_cli_help_matches_the_workflow_inventory() {
    let inventory = inventory();
    let roots = root_fields();
    let mut expected = expected(inventory.active(&roots), |record| &record.cli);
    if cfg!(windows) {
        expected.retain(|name, _| !name.starts_with("model address"));
    }
    for (path, task) in expected.clone() {
        if let Some((parent, _)) = path.rsplit_once(' ')
            && parent.contains(' ')
        {
            expected.entry(parent).or_default().extend(task);
        }
    }
    let anima = Anima::new();
    let mut todo: Vec<String> = command_children(&anima, "")
        .await
        .into_iter()
        .filter(|name| NAMESPACES.contains(&name.as_str()))
        .collect();
    let mut actual = BTreeSet::new();
    while let Some(parent) = todo.pop() {
        let is_group = !parent.contains(' ');
        let shared = inventory.shared_exclusions.cli.contains_key(&parent);
        if !is_group {
            actual.insert(parent.clone());
        }
        if !shared {
            todo.extend(command_children(&anima, &parent).await);
        }
    }
    for path in expected.keys() {
        let Some((command, flag)) = path.rsplit_once(" --") else {
            continue;
        };
        if actual.contains(command) && has_option(&help(&anima, command).await, flag) {
            actual.insert((*path).to_owned());
        }
    }
    check_both_ways(
        "CLI command",
        &expected,
        &actual,
        &inventory.shared_exclusions.cli,
    );
}

async fn help(anima: &Anima, path: &str) -> String {
    let args: Vec<_> = path.split_whitespace().chain(["--help"]).collect();
    let outcome = anima.run(&args).await;
    assert_eq!(outcome.code, 0, "help for {path}: {outcome:?}");
    outcome.stdout
}

fn has_option(help: &str, flag: &str) -> bool {
    let Some((_, options)) = help.split_once("Options:\n") else {
        return false;
    };
    options
        .lines()
        .take_while(|line| !line.trim().is_empty())
        .any(|line| {
            let name = line.trim_start().split("  ").next().unwrap_or_default();
            name.split_whitespace()
                .any(|part| part.trim_end_matches(',').strip_prefix("--") == Some(flag))
        })
}

async fn command_children(anima: &Anima, path: &str) -> Vec<String> {
    let help = help(anima, path).await;
    let entries: Vec<&str> = if path.is_empty() {
        // `anima --help` lists the commands under one heading for each group.
        let (commands, _) = help.split_once("\nOptions:\n").expect("the options");
        commands.lines().collect()
    } else {
        let Some((_, entries)) = help.split_once("Commands:\n") else {
            return Vec::new();
        };
        entries
            .lines()
            .take_while(|line| !line.trim().is_empty())
            .collect()
    };
    entries
        .into_iter()
        .filter_map(|line| {
            let rest = line.strip_prefix("  ")?;
            if rest.starts_with(' ') {
                return None;
            }
            let command = rest.split_whitespace().next()?;
            (command != "help").then(|| {
                path.split_whitespace()
                    .chain([command])
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        })
        .collect()
}

#[tokio::test]
async fn h63_hosting_mcp_discovery_matches_the_workflow_inventory() {
    let inventory = inventory();
    let roots = root_fields();
    let expected = expected(inventory.active(&roots), |record| &record.mcp);
    let hub = hub().await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, LOGIN_TOKEN, &[]).await;
    let actual = session
        .tool_names()
        .await
        .into_iter()
        .filter(|name| {
            name.strip_prefix("anima_")
                .and_then(|rest| rest.split('_').next())
                .is_some_and(|group| NAMESPACES.contains(&group))
        })
        .collect();
    session.finish().await;
    check_both_ways(
        "MCP tool",
        &expected,
        &actual,
        &inventory.shared_exclusions.mcp,
    );
}
