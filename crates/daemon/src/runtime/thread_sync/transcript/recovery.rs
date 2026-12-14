//! THR-023, OD-THR22. A restarted runner has rows but no retained updates.
//! Recover only conversation text, never a tool call, request or command.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use agent_threads::EntryKind;
use agent_threads::control::{RunState, ThreadRow};
use agent_threads::sessions::reads::changes;
use chrono::{DateTime, Utc};
use daemon_core::wire::{ThreadEntry, ThreadSummary};
use uuid::Uuid;

use super::{Home, Journal, MAX_PENDING, SETTINGS, UsageSettings, authorized, content};
use crate::runtime::node_sessions::located;

#[derive(Default)]
pub(in crate::runtime::thread_sync) struct Recovery {
    tried: HashMap<Uuid, Instant>,
}

pub(in crate::runtime::thread_sync) struct Scan<'a> {
    pub(super) sharing: (&'a Home, &'a UsageSettings),
    user: &'a Path,
    threads: &'a [ThreadRow],
    tried: &'a mut HashMap<Uuid, Instant>,
    used: bool,
}

impl Recovery {
    pub(in crate::runtime::thread_sync) fn scan<'a>(
        &'a mut self,
        user: &'a Path,
        threads: &'a [ThreadRow],
        sharing: (&'a Home, &'a UsageSettings),
    ) -> Scan<'a> {
        self.tried
            .retain(|_, at| at.elapsed() < Duration::from_mins(15));
        Scan {
            sharing,
            user,
            threads,
            tried: &mut self.tried,
            used: false,
        }
    }
}

struct Source {
    user: PathBuf,
    folder: PathBuf,
    session: String,
    program: String,
    started: DateTime<Utc>,
}

impl Scan<'_> {
    pub(super) fn in_scope(&self, id: Uuid, scope: &super::sharing::Consent) -> bool {
        self.threads
            .iter()
            .any(|thread| thread.id == id && scope.includes(&thread.folder, thread.started))
    }

    pub(super) async fn recover(&mut self, row: &ThreadSummary, journal: &mut Journal) {
        // At most one file search per publication tick, off the async executor.
        if self.used || self.tried.contains_key(&row.runner_id) {
            return;
        }
        let Some(thread) = self.threads.iter().find(|t| t.id == row.runner_id) else {
            return;
        };
        let Some(session) = &thread.session else {
            return;
        };
        if !matches!(thread.state, RunState::Stopped | RunState::Idle)
            || thread.profile.is_some()
            || thread.lineage.is_some()
            || self.threads.iter().any(|t| {
                t.id != thread.id
                    && t.program == thread.program
                    && t.session.as_ref() == Some(session)
            })
        {
            return;
        }
        let source = Source {
            user: self.user.to_owned(),
            folder: thread.folder.clone(),
            session: session.clone(),
            program: row.program.clone(),
            started: thread.started,
        };
        self.used = true;
        self.tried.insert(row.runner_id, Instant::now());
        let (home, policy) = self.sharing;
        let owned = (home.clone(), policy.clone());
        let read = tokio::task::spawn_blocking(move || source.messages(&owned.0, &owned.1)).await;
        if let Ok(Some(messages)) = read
            && authorized(home, policy)
        {
            journal.recover(messages);
        }
    }
}

impl Source {
    fn messages(&self, home: &Home, policy: &UsageSettings) -> Option<Vec<serde_json::Value>> {
        if policy.off || !authorized(home, policy) {
            return None;
        }
        // Do not backfill conversations from before this device opted in.
        let enabled: DateTime<Utc> = home
            .dir()
            .join(SETTINGS)
            .metadata()
            .ok()?
            .modified()
            .ok()?
            .into();
        if self.started < enabled {
            return None;
        }
        let mut thread = located(&self.user, policy, &self.program, &self.session)?;
        if thread.folder.as_deref().map(Path::new) != Some(self.folder.as_path())
            || thread.started.is_none_or(|start| start < self.started)
            || thread.dropped != 0
        {
            return None;
        }
        thread.entries.retain(|e| {
            e.at.is_some_and(|at| at >= self.started)
                && matches!(e.kind, EntryKind::Prompt { .. } | EntryKind::Reply { .. })
        });
        if !matches!(thread.entries.first()?.kind, EntryKind::Prompt { .. }) {
            return None;
        }
        Some(
            changes(&thread.entries)
                .into_iter()
                .filter_map(|(_, change)| content(change))
                .collect(),
        )
    }
}

impl Journal {
    fn recover(&mut self, messages: Vec<serde_json::Value>) {
        if !self.can_recover() || messages.is_empty() {
            return;
        }
        // File offsets are not runner sequences. Keep the runner cursor intact.
        let skip = messages
            .len()
            .saturating_sub(MAX_PENDING.saturating_sub(self.pending.len()));
        for content in messages.into_iter().skip(skip) {
            self.only_state = false;
            let sequence = self.accepted + i64::try_from(self.pending.len()).unwrap_or(0) + 1;
            self.pending.push(ThreadEntry { sequence, content });
        }
    }
}

#[cfg(test)]
mod tests;
