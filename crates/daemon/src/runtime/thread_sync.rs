mod marks;
mod transcript;
mod wakes;

#[cfg(test)]
mod tests;

pub(crate) use marks::adopt;
pub(crate) use transcript::{enabled as transcripts_enabled, workspace};
pub(crate) use wakes::publication_requested;

use std::{collections::BTreeMap, path::Path};

use agent_threads::control::{Action, Outcome, RunState, ThreadRow};
use agent_threads::drive::Program;
use chrono::{DateTime, Utc};
use daemon_core::wire::{ThreadSummaries, ThreadSummary};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::agent_usage::runner;
use crate::{
    config::{agent_usage::UsageSettings, home::Home, private_file},
    push::Event,
    readers::agent_sessions::{shared_repository, user_home},
    remote_code::Store,
};

/// The program whose threads go only to a hub that said that it keeps them (K8 Section 8.2).
pub(crate) const GROK: &str = "grok";

const REVISION: &str = "thread-summary-revision";

pub(crate) use super::HubTarget as Target;

struct Offered {
    rows: Vec<ThreadSummary>,
    requests: BTreeMap<Uuid, i64>,
}

pub(in crate::runtime) async fn publish(
    home: Home,
    events: mpsc::Sender<Event>,
    target: Target,
    user: std::path::PathBuf,
) {
    let mut wakes = wakes::start(&home);
    let mut last = None;
    let mut previous_policy = None;
    let mut recovery = transcript::Recovery::default();
    loop {
        wakes.next().await;
        let Ok(settings) = UsageSettings::read(&home) else {
            last = None;
            transcript::discard_unshared(&home, target.device, &[]);
            if events.send(Event::ThreadSummaries(None)).await.is_err() {
                return;
            }
            continue;
        };
        if settings.off {
            last = None;
            transcript::discard_unshared(&home, target.device, &[]);
            if events.send(Event::ThreadSummaries(None)).await.is_err() {
                return;
            }
            continue;
        }
        if previous_policy.as_ref() != Some(&settings) {
            last = None;
            previous_policy = Some(settings.clone());
        }
        let Some(Outcome::Threads { threads, .. }) = call(&home, Action::List).await else {
            continue;
        };
        let mut rows: Vec<_> = threads
            .iter()
            .filter_map(|row| summary(row, &user, &settings))
            .collect();
        marks::attach(&home, &threads, &mut rows).await;
        rows.sort_unstable_by_key(|row| row.runner_id);
        let permitted: Vec<_> = rows.iter().map(|row| row.runner_id).collect();
        transcript::discard_unshared(&home, target.device, &permitted);
        let priority = Store::at(&home)
            .publication_requests(target.device, &target.origin)
            .unwrap_or_default();
        if let Some(batch) = revised(&home, rows, last.as_ref(), &priority) {
            let snapshot = Offered {
                rows: batch.summaries.clone(),
                requests: priority,
            };
            if !offer(&events, batch, &settings, &snapshot.requests).await {
                return;
            }
            last = Some(snapshot);
        }
        if let Some(snapshot) = &last {
            let scan = recovery.scan(&user, &threads, (&home, &settings));
            transcript::publish(&target, &snapshot.rows, &permitted, scan).await;
        }
    }
}

async fn call(home: &Home, action: Action) -> Option<Outcome> {
    let home = home.dir().to_str()?;
    let env = |name: &str| (name == "ANIMA_DAEMON_HOME").then(|| home.to_owned());
    runner::call(env, action).await
}

async fn offer(
    events: &mpsc::Sender<Event>,
    batch: ThreadSummaries,
    settings: &UsageSettings,
    priority: &BTreeMap<Uuid, i64>,
) -> bool {
    events
        .send(Event::ThreadSummaries(Some((
            batch,
            settings.clone(),
            priority.keys().copied().collect(),
        ))))
        .await
        .is_ok()
}

fn summary(row: &ThreadRow, user: &Path, settings: &UsageSettings) -> Option<ThreadSummary> {
    let repository = shared_repository(user, &row.folder, settings)?.name;
    let program = match row.program {
        Program::ClaudeCode => "claude_code",
        Program::Codex => "codex",
        Program::Grok => GROK,
        // The hub keeps no thread of these two yet: it stays on its computer.
        Program::Copilot | Program::Opencode => return None,
    };
    let state = match row.state {
        RunState::Starting => "starting",
        RunState::Working => "working",
        RunState::NeedsYou => "needs_you",
        RunState::Idle => "idle",
        RunState::Stopped => "stopped",
        RunState::Unknown => "unknown",
    };
    Some(ThreadSummary {
        runner_id: row.id,
        program: program.to_owned(),
        state: state.to_owned(),
        title: row
            .title
            .chars()
            .filter(|ch| !ch.is_control())
            .take(80)
            .collect(),
        started_at: row.started,
        activity_at: [row.prompted, row.turn_ended]
            .into_iter()
            .flatten()
            .fold(row.started, chrono::DateTime::max),
        revision: 0,
        repository,
        prompted_at: row.prompted,
        marks: None,
    })
}

fn revised(
    home: &Home,
    rows: Vec<ThreadSummary>,
    last: Option<&Offered>,
    priority: &BTreeMap<Uuid, i64>,
) -> Option<ThreadSummaries> {
    let old = last.map_or(&[][..], |snapshot| snapshot.rows.as_slice());
    if last.is_some()
        && rows.len() == old.len()
        && rows
            .iter()
            .zip(old)
            .all(|(row, old)| already_current(row, old, priority, last))
    {
        return None;
    }
    let revision = revision(home).or_else(|| {
        tracing::warn!("thread summary revision could not be stored");
        None
    })?;
    let now = Utc::now();
    let count = u32::try_from(rows.len()).ok()?;
    let summaries = rows
        .into_iter()
        .map(|row| {
            let before = old
                .binary_search_by_key(&row.runner_id, |old| old.runner_id)
                .ok()
                .map(|at| &old[at]);
            match before {
                Some(old) if already_current(&row, old, priority, last) => old.clone(),
                _ => ThreadSummary {
                    revision,
                    activity_at: active_at(&row, before, now),
                    ..row
                },
            }
        })
        .collect();
    Some(ThreadSummaries {
        count,
        count_revision: revision,
        summaries,
    })
}

/// The newest work of a thread: what the runner says, or now for a state that changed since the
/// last list. A mark, a title or a restart of the daemon is no work.
fn active_at(
    row: &ThreadSummary,
    before: Option<&ThreadSummary>,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    before.map_or(row.activity_at, |old| {
        let seen = if old.state == row.state {
            old.activity_at
        } else {
            now
        };
        row.activity_at.max(seen)
    })
}

fn already_current(
    row: &ThreadSummary,
    old: &ThreadSummary,
    priority: &BTreeMap<Uuid, i64>,
    last: Option<&Offered>,
) -> bool {
    priority.get(&row.runner_id).is_none_or(|minimum| {
        // An ordinary summary may already have a newer revision than an unseen request.
        last.is_some_and(|snapshot| snapshot.requests.get(&row.runner_id) == Some(minimum))
            && old.revision >= *minimum
    }) && same(row, old)
}

fn same(row: &ThreadSummary, old: &ThreadSummary) -> bool {
    row.runner_id == old.runner_id
        && row.state == old.state
        && row.title == old.title
        && row.program == old.program
        && row.repository == old.repository
        && row.started_at == old.started_at
        && row.prompted_at == old.prompted_at
        && row.marks == old.marks
        && row.activity_at <= old.activity_at
}

pub(crate) fn revision(home: &Home) -> Option<i64> {
    next_revision(home, REVISION)
}

/// The next revision of the list kept in the private file `name` of `home`: greater than each
/// before it, also across restarts, and at most 2⁵³ − 1. `None` when it cannot be stored.
pub(crate) fn next_revision(home: &Home, name: &str) -> Option<i64> {
    use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
    let writing = open(
        home.dir().join(format!("{name}.lock")),
        OFlags::CREATE | OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )
    .ok()?;
    flock(&writing, FlockOperation::NonBlockingLockExclusive).ok()?;

    let stored = private_file::read(&home.dir().join(name)).ok()?;
    let previous = stored.as_ref().map_or(Some(0_i64), |bytes| {
        std::str::from_utf8(bytes).ok()?.parse().ok()
    })?;
    let revision = previous.checked_add(1)?.max(Utc::now().timestamp_micros());
    if revision > (1_i64 << 53) - 1 {
        return None;
    }
    private_file::write(home.dir(), name, revision.to_string().as_bytes()).ok()?;
    Some(revision)
}

pub(crate) fn remote_publishable(home: &Home, row: &ThreadRow) -> bool {
    let Some(user) = user_home(|name| std::env::var(name).ok()) else {
        return false;
    };
    let Ok(settings) = UsageSettings::read(home) else {
        return false;
    };
    (transcripts_enabled(home)
        || workspace(home).is_some_and(|permit| permit.includes(&row.folder, row.started)))
        && summary(row, &user, &settings).is_some()
}
