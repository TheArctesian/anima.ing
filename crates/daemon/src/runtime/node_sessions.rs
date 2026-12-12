//! The agent sessions of this computer for the hub (THR-286 to THR-288, K8 Section 13, TH202):
//! the references of all sessions of Claude Code and Codex, also those that Anima did not start,
//! and the answers to the reads of their content.
//!
//! What the person set holds for both:
//!
//! - the settings of agent usage (`agent-usage.json`): when they are off, or cannot be read, the
//!   hub gets an empty list; a session of an excluded folder or repository is in no list and no
//!   read (THR-009, AIS-008, AIS-023);
//! - the switch of OD-THR19 (`thread-sync.json`, `shareTranscripts`): the content of a session
//!   leaves this computer only while it is on. While it is off, the daemon still holds the request
//!   for reads and answers each read `not_shared` before it opens any session file, so the hub
//!   says that this computer does not share the session, not that it is down (R-769).
//!
//! Nothing here logs a title, a path or content (LOG-007).

mod poll;
mod reads;
pub(crate) use reads::listed_folder;
pub(super) use reads::located;
mod references;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use daemon_core::agent_usage::is_repository;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use super::HubTarget;
use super::thread_sync::{publish, transcripts_enabled};
use crate::config::{agent_usage::UsageSettings, home::Home};
use crate::push::Event;
use crate::readers::agent_sessions::{shared_repository, user_home};

/// Starts the summaries of the threads of the runner (TH20), the references and the reads; none
/// for a daemon that cannot see a user's files (the system unit, AIS-024).
pub(super) fn begin(
    home: &Home,
    events: mpsc::Sender<Event>,
    target: HubTarget,
    env: impl Fn(&str) -> Option<String>,
) -> JoinSet<()> {
    let mut tasks = JoinSet::new();
    if let Some(user) = user_home(env) {
        tasks.spawn(publish(
            home.clone(),
            events.clone(),
            target.clone(),
            user.clone(),
        ));
        tasks.spawn(references::publish(home.clone(), events, user.clone()));
        tasks.spawn(poll::run(home.clone(), target, user));
    }
    tasks
}

/// The settings of agent usage, while they let the sessions be named to the hub.
fn sharing_settings(home: &Home) -> Option<UsageSettings> {
    UsageSettings::read(home)
        .ok()
        .filter(|settings| !settings.off)
}

/// Whether the content of a session may leave this computer now, and under which settings.
#[derive(Clone, Debug)]
enum Sharing {
    /// The switch of OD-THR19 is off: no session file is opened for a read.
    NotShared,
    /// The settings of agent usage are off or unreadable: the hub may know of no session.
    Unnamed,
    Shared(UsageSettings),
}

/// What the switch of OD-THR19 and the settings of agent usage let a read give. The switch is
/// read first, so that a read while it is off never depends on the session files.
fn sharing(home: &Home) -> Sharing {
    if !transcripts_enabled(home) {
        return Sharing::NotShared;
    }
    sharing_settings(home).map_or(Sharing::Unnamed, Sharing::Shared)
}

/// Whether the hub may know of a session, by the exclusions of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Project {
    /// No exclusion holds it; the name of its repository, when it has one that the wire takes.
    Shared(Option<String>),
    Excluded,
}

/// The project of a session in `folder`. A session that names no folder is excluded as soon as
/// any exclusion is set.
fn project(user: &Path, folder: Option<&str>, settings: &UsageSettings) -> Project {
    let shared = match folder {
        Some(folder) => shared_repository(user, &PathBuf::from(folder), settings)
            .map(|repository| repository.name.filter(|name| is_repository(name))),
        None => (settings.excluded_folders.is_empty() && settings.excluded_repositories.is_empty())
            .then_some(None),
    };
    shared.map_or(Project::Excluded, Project::Shared)
}
