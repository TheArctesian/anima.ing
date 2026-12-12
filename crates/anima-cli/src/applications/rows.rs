//! Group application inventory by its identity on the target machine (H78, HOST-051).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Machine;
use super::documents::application_inventory::{
    ApplicationInventoryContainers as Container, ContainerHealth, ContainerState,
};
use crate::output::text::enum_name;

#[derive(
    Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, clap::ValueEnum, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    Managed,
    Project,
    Container,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Application {
    pub selection_id: String,
    pub device_id: String,
    pub machine: Option<String>,
    pub managed_application_id: Option<String>,
    pub name: String,
    pub kind: Kind,
    /// Reported by the machine for a whole unmanaged Compose project. Null if unknown or inapplicable.
    pub adopted: Option<bool>,
    pub state: String,
    pub container_count: usize,
    pub running_count: usize,
    pub members: Vec<Member>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Member {
    pub(crate) id: String,
    pub(crate) name: String,
    state: String,
    health: String,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Identity {
    Managed(String),
    Project(String),
    Container(String),
}

impl Identity {
    fn of(container: &Container) -> Self {
        if let Some(id) = &container.managed_application_id {
            Self::Managed(id.clone())
        } else if let Some(project) = &container.compose_project {
            Self::Project(project.clone())
        } else {
            Self::Container(container.id.clone())
        }
    }

    const fn kind(&self) -> Kind {
        match self {
            Self::Managed(_) => Kind::Managed,
            Self::Project(_) => Kind::Project,
            Self::Container(_) => Kind::Container,
        }
    }

    fn selection(&self) -> String {
        match self {
            Self::Managed(id) => id.clone(),
            Self::Project(name) => {
                let mut encoded = reqwest::Url::parse("https://inventory.invalid").expect("a URL");
                encoded.query_pairs_mut().append_pair("project", name);
                format!(
                    "project:{}",
                    encoded
                        .query()
                        .unwrap_or_default()
                        .trim_start_matches("project=")
                )
            }
            Self::Container(id) => format!("container:{id}"),
        }
    }

    fn application(
        &self,
        rows: &[Container],
        machine: &Machine,
        whole_project: bool,
    ) -> Application {
        let kind = self.kind();
        let running_count = rows
            .iter()
            .filter(|row| matches!(row.state, ContainerState::RUNNING))
            .count();
        let name = match self {
            Self::Project(name) => name.clone(),
            Self::Managed(_) => rows
                .iter()
                .filter_map(|row| row.compose_project.as_deref())
                .min()
                .map_or_else(|| rows[0].name.clone(), str::to_owned),
            Self::Container(_) => rows[0].name.clone(),
        };
        Application {
            selection_id: self.selection(),
            device_id: machine.id.clone(),
            machine: machine.name.clone(),
            managed_application_id: match self {
                Self::Managed(id) => Some(id.clone()),
                _ => None,
            },
            name,
            kind,
            adopted: adopted(kind, rows, whole_project),
            state: group_state(kind, rows, running_count, whole_project),
            container_count: rows.len(),
            running_count,
            members: rows
                .iter()
                .map(|row| Member {
                    id: row.id.clone(),
                    name: row.name.clone(),
                    state: enum_name(&row.state),
                    health: enum_name(&row.health),
                })
                .collect(),
        }
    }
}

pub(super) fn applications(containers: Vec<Container>, machine: &Machine) -> Vec<Application> {
    let mut groups: BTreeMap<Identity, Vec<Container>> = BTreeMap::new();
    let mut projects = BTreeMap::<String, usize>::new();
    for container in containers {
        if let Some(project) = &container.compose_project {
            *projects.entry(project.clone()).or_default() += 1;
        }
        groups
            .entry(Identity::of(&container))
            .or_default()
            .push(container);
    }
    let mut rows: Vec<_> = groups
        .into_iter()
        .map(|(identity, mut members)| {
            members.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
            let project = members[0].compose_project.as_ref();
            let whole_project = project.and_then(|name| projects.get(name)) == Some(&members.len())
                && members
                    .iter()
                    .all(|member| member.compose_project.as_ref() == project);
            identity.application(&members, machine, whole_project)
        })
        .collect();
    rows.sort_by(|a, b| (&a.name, &a.selection_id).cmp(&(&b.name, &b.selection_id)));
    rows
}

fn adopted(kind: Kind, rows: &[Container], whole_project: bool) -> Option<bool> {
    if kind != Kind::Project || !whole_project {
        return None;
    }
    let reported = rows[0].compose_adopted?;
    rows.iter()
        .all(|row| row.compose_adopted == Some(reported))
        .then_some(reported)
}

fn group_state(kind: Kind, rows: &[Container], running: usize, whole_project: bool) -> String {
    // The hub's Compose state is scoped to the Docker project. The managed ID can
    // split that project, so the selected application's state uses its observed members.
    if kind == Kind::Container {
        return enum_name(&rows[0].state);
    }
    if whole_project && let Some(observed) = &rows[0].compose_project_state {
        return enum_name(observed);
    }
    let state = if rows
        .iter()
        .any(|row| matches!(row.state, ContainerState::RESTARTING | ContainerState::DEAD))
    {
        "FAILING"
    } else if rows.iter().any(|row| {
        matches!(
            row.state,
            ContainerState::UNKNOWN | ContainerState::Other(_)
        )
    }) {
        "UNKNOWN"
    } else if running == 0 {
        if rows
            .iter()
            .any(|row| matches!(row.state, ContainerState::PAUSED))
        {
            "PAUSED"
        } else {
            "STOPPED"
        }
    } else if running < rows.len() {
        "PARTLY_RUNNING"
    } else if rows
        .iter()
        .any(|row| matches!(row.health, ContainerHealth::UNHEALTHY))
    {
        "UNHEALTHY"
    } else {
        "RUNNING"
    };
    state.to_owned()
}

impl Application {
    pub(crate) fn matches(&self, kind: Option<Kind>, query: &str) -> bool {
        kind.is_none_or(|kind| self.kind == kind)
            && (self.name.to_lowercase().contains(query)
                || self
                    .members
                    .iter()
                    .any(|member| member.name.to_lowercase().contains(query)))
    }
}
