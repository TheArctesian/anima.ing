//! The applications of the machine: managed ones by their record, then Compose projects, then
//! single containers, as the Hosting list groups them (HOST-034).
use super::shape::{App, AppState, Apps, MOST_APPS, plain};
use crate::linux::workloads::{Container, Health};
use std::{cmp::Ordering, collections::BTreeMap, fmt::Write as _};

const MOST_NAME: usize = 64;
const MOST_ID: usize = 128;

pub fn apps(containers: &[Container]) -> Apps {
    let mut groups: BTreeMap<String, Vec<&Container>> = BTreeMap::new();
    for container in containers {
        groups
            .entry(identity(container))
            .or_default()
            .push(container);
    }
    let mut items: Vec<_> = groups
        .into_iter()
        .map(|(id, members)| App {
            name: name(&members).unwrap_or_else(|| id.clone()),
            state: state(&members),
            id,
        })
        .collect();
    items.sort_by(|a, b| {
        a.state
            .cmp(&b.state)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
    let count = |states: &[AppState]| {
        let items = items.iter();
        items.filter(|item| states.contains(&item.state)).count()
    };
    let (running, stopped, unhealthy, unknown) = (
        count(&[AppState::Running]),
        count(&[AppState::Stopped, AppState::Paused]),
        count(&[
            AppState::Unhealthy,
            AppState::PartlyRunning,
            AppState::Failing,
        ]),
        count(&[AppState::Unknown]),
    );
    let more = items.len().saturating_sub(MOST_APPS);
    items.truncate(MOST_APPS);
    Apps {
        running,
        stopped,
        unhealthy,
        unknown,
        items,
        more,
    }
}

/// The same id that the client gives the group. A label too long for an id names no project.
fn identity(container: &Container) -> String {
    let named = match (&container.application, container.project.as_str()) {
        (Some(application), _) => Some(application.clone()),
        (None, "") => None,
        (None, project) => Some(format!("project:{}", encoded(project))),
    };
    named
        .filter(|id| !id.is_empty() && id.len() <= MOST_ID)
        .unwrap_or_else(|| format!("container:{}", container.id))
}

/// As `URLSearchParams` writes a value.
fn encoded(text: &str) -> String {
    text.bytes().fold(String::new(), |mut out, byte| {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte.into());
            }
            b' ' => out.push('+'),
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
        out
    })
}

fn name(members: &[&Container]) -> Option<String> {
    let first = |names: Vec<&str>| {
        let mut names: Vec<_> = names
            .into_iter()
            .filter_map(|name| plain(name, MOST_NAME))
            .collect();
        names.sort_unstable();
        names.into_iter().next()
    };
    first(members.iter().map(|member| &*member.project).collect())
        .or_else(|| first(members.iter().map(|member| &*member.name).collect()))
}

fn state(members: &[&Container]) -> AppState {
    let any = |states: &[&str]| {
        members
            .iter()
            .any(|member| states.contains(&&*member.state))
    };
    let running = members
        .iter()
        .filter(|member| member.state == "running")
        .count();
    if any(&["restarting", "dead"]) {
        return AppState::Failing;
    }
    let all_known = members
        .iter()
        .all(|member| ["running", "paused", "exited", "created"].contains(&&*member.state));
    if !all_known {
        return AppState::Unknown;
    }
    match running.cmp(&members.len()) {
        Ordering::Less if running > 0 => AppState::PartlyRunning,
        Ordering::Less if any(&["paused"]) => AppState::Paused,
        Ordering::Less => AppState::Stopped,
        _ if members
            .iter()
            .any(|member| matches!(member.health, Some(Health::Unhealthy))) =>
        {
            AppState::Unhealthy
        }
        _ => AppState::Running,
    }
}
