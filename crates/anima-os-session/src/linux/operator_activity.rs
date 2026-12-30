//! Recent changes made through the authenticated local management session.
mod action;
mod history;

use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::SystemTime,
};

use nix::unistd::{Uid, User};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub(super) use self::action::Action;
use self::history::History;

const ROOT: &str = "/persist/anima-console-activity";

/// An action in the saved history. After a rollback the history can name one that only a later
/// version knows; it stays in the history as it is.
#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum Recorded {
    Known(Action),
    Unknown(String),
}

impl Recorded {
    const fn label(&self) -> &'static str {
        match self {
            Self::Known(action) => action.label(),
            Self::Unknown(_) => "An action of another version",
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Outcome {
    Requested,
    Accepted,
    Failed,
}

impl Outcome {
    const fn label(self) -> &'static str {
        match self {
            Self::Requested => "Outcome unavailable",
            Self::Accepted => "Accepted",
            Self::Failed => "Reported failure",
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Actor {
    uid: Option<u32>,
    account: Option<String>,
}

impl Actor {
    fn local() -> Self {
        // The installed wrapper is started by sudo. Resolve the sudo-assigned UID locally.
        let uid = match std::env::var("SUDO_UID") {
            Ok(value) => value.parse().ok(),
            Err(std::env::VarError::NotPresent) => Some(Uid::effective().as_raw()),
            Err(std::env::VarError::NotUnicode(_)) => None,
        };
        let account = uid
            .and_then(|uid| User::from_uid(Uid::from_raw(uid)).ok().flatten())
            .map(|user| {
                user.name
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(64)
                    .collect()
            });
        Self { uid, account }
    }

    fn label(&self) -> String {
        self.account
            .as_ref()
            .filter(|account| !account.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                self.uid.map_or_else(
                    || "Unknown local account".to_owned(),
                    |uid| format!("UID {uid}"),
                )
            })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: Uuid,
    actor: Actor,
    action: Recorded,
    at_ms: u64,
    outcome: Outcome,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    account: String,
    action: &'static str,
    at_ms: u64,
    outcome: &'static str,
}

#[derive(Serialize)]
pub(super) struct Snapshot {
    entries: Vec<Row>,
    complete: bool,
}

pub(super) struct OperatorActivity {
    actor: Actor,
    incomplete: AtomicBool,
}

impl OperatorActivity {
    pub(super) fn new() -> Self {
        Self {
            actor: Actor::local(),
            incomplete: AtomicBool::new(false),
        }
    }

    pub(super) async fn begin(&self, action: Action) -> Option<Uuid> {
        let id = Uuid::now_v7();
        let at_ms = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .ok()
            .and_then(|duration| u64::try_from(duration.as_millis()).ok())
            .unwrap_or_default();
        let entry = Entry {
            id,
            actor: self.actor.clone(),
            action: Recorded::Known(action),
            at_ms,
            outcome: Outcome::Requested,
        };
        let written = tokio::task::spawn_blocking(move || current().append(entry)).await;
        self.recorded(written.is_ok_and(|result| result.is_ok()))
            .then_some(id)
    }

    pub(super) async fn finish(&self, id: Uuid, accepted: bool) {
        let outcome = if accepted {
            Outcome::Accepted
        } else {
            Outcome::Failed
        };
        let written = tokio::task::spawn_blocking(move || current().finish(id, outcome)).await;
        self.recorded(written.is_ok_and(|result| result.is_ok()));
    }

    pub(super) async fn snapshot(&self) -> Option<Snapshot> {
        let entries = tokio::task::spawn_blocking(|| current().read())
            .await
            .ok()?
            .ok()?;
        Some(Snapshot {
            entries: entries
                .into_iter()
                .map(|entry| Row {
                    account: entry.actor.label(),
                    action: entry.action.label(),
                    at_ms: entry.at_ms,
                    outcome: entry.outcome.label(),
                })
                .collect(),
            complete: !self.incomplete.load(Ordering::Relaxed),
        })
    }

    fn recorded(&self, success: bool) -> bool {
        if !success && !self.incomplete.swap(true, Ordering::Relaxed) {
            eprintln!("anima-os-session: action history could not be saved");
        }
        success
    }
}

fn current() -> History<'static> {
    History::new(Path::new(ROOT), Uid::effective().as_raw())
}
