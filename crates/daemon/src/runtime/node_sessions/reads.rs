//! The answer to one read of a session (K8 Section 13.2, THR-288): the entries of the session
//! file, made safe as a transcript upload is (secrets redacted, no NUL, at most 32 KiB each),
//! `gone` when this computer has no such session that the person lets the hub read, or
//! `not_shared` while the switch of OD-THR19 is off (R-769).
//!
//! The read comes from the hub, which the daemon does not trust with a path: its identifier is
//! only compared with the names of the session files that [`files::find`] gives, and never
//! joined to a folder.

use std::path::{Path, PathBuf};

use agent_threads::Thread;
use agent_threads::sessions::files::{self, SessionFile};
use agent_threads::sessions::reads::{changes, page};
use agent_threads::sessions::references::{program, reference};
use daemon_core::agent_usage::is_session_id;
use daemon_core::wire::{
    SessionContent, SessionContentState, SessionRead, ThreadEntry, after_sequence,
};
use uuid::Uuid;

use super::references::MOST_GLANCED;
use super::{Project, Sharing, project};
use crate::config::agent_usage::UsageSettings;
use crate::runtime::thread_content::content;

/// The most files whose name could be the session that one read opens.
const MOST_CANDIDATES: usize = 16;

/// The answer to `read` for the device `device` under `rule`: no session file is opened unless
/// the rule shares content. Blocking.
pub(super) fn answer_by(
    rule: &Sharing,
    user: &Path,
    device: Uuid,
    read: &SessionRead,
) -> SessionContent {
    match rule {
        Sharing::NotShared => empty(device, read, SessionContentState::NotShared),
        Sharing::Unnamed => empty(device, read, SessionContentState::Gone),
        Sharing::Shared(settings) => answer(user, settings, device, read),
    }
}

/// An answer that carries no content, with the state that says why.
fn empty(device: Uuid, read: &SessionRead, state: SessionContentState) -> SessionContent {
    SessionContent {
        device,
        read: read.read,
        state,
        entries: Vec::new(),
        more: false,
    }
}

/// The answer to `read` for the device `device` from the sessions under `user`. Blocking.
pub(super) fn answer(
    user: &Path,
    settings: &UsageSettings,
    device: Uuid,
    read: &SessionRead,
) -> SessionContent {
    let gone = empty(device, read, SessionContentState::Gone);
    let after = match read.after.as_deref().map(after_sequence) {
        None => None,
        Some(Some(after)) => Some(after),
        Some(None) => return gone,
    };
    let Some(thread) = located(user, settings, &read.program, &read.id) else {
        return gone;
    };
    let (given, more) = page(changes(&thread.entries), after);
    let entries = given
        .into_iter()
        .filter_map(|(sequence, change)| {
            Some(ThreadEntry {
                sequence,
                content: content(change)?,
            })
        })
        .collect();
    let answer = SessionContent {
        state: SessionContentState::Read,
        entries,
        more,
        ..gone
    };
    if answer.fits(after) {
        answer
    } else {
        SessionContent {
            state: SessionContentState::Gone,
            entries: Vec::new(),
            more: false,
            ..answer
        }
    }
}

/// The whole thread of the session `id` of `program_name`, when this computer has it and no
/// exclusion holds it.
pub(in crate::runtime) fn located(
    user: &Path,
    settings: &UsageSettings,
    program_name: &str,
    id: &str,
) -> Option<Thread> {
    let source = program(program_name)?;
    if !is_session_id(id) {
        return None;
    }
    let file = files::find(user)
        .into_iter()
        .filter(|file| file.source == source && named(file, id))
        .take(MOST_CANDIDATES)
        .find(|file| {
            files::glance(file).is_ok_and(|thread| {
                thread.id.as_deref() == Some(id) && shared(user, &thread, settings)
            })
        })?;
    let thread = files::read(&file).ok()?;
    // The file may have changed since the glance: the whole read must still be that session.
    (thread.id.as_deref() == Some(id) && shared(user, &thread, settings)).then_some(thread)
}

/// The working folder of the session `id` of `program_name`, as its file names it, when the
/// list of this computer (K8 Section 13.1) can hold that session: among the session files that
/// the list reads, with a time, and in no excluded folder or repository. A continue of a session
/// takes it from here (K10 Section 6.5, TH209). Reads the start and the end of at most
/// [`MOST_CANDIDATES`] files, never the content; blocking.
pub(crate) fn listed_folder(
    user: &Path,
    settings: &UsageSettings,
    program_name: &str,
    id: &str,
) -> Option<PathBuf> {
    let source = program(program_name)?;
    if !is_session_id(id) {
        return None;
    }
    files::find(user)
        .into_iter()
        .take(MOST_GLANCED)
        .filter(|file| file.source == source && named(file, id))
        .take(MOST_CANDIDATES)
        .find_map(|file| {
            let thread = files::glance(&file).ok()?;
            let changed = file.modified.map(chrono::DateTime::<chrono::Utc>::from);
            let listed = reference(source, &thread, changed).is_some_and(|row| row.id == id);
            (listed && shared(user, &thread, settings))
                .then(|| thread.folder.map(PathBuf::from))
                .flatten()
        })
}

fn shared(user: &Path, thread: &Thread, settings: &UsageSettings) -> bool {
    matches!(
        project(user, thread.folder.as_deref(), settings),
        Project::Shared(_)
    )
}

/// Whether the name of `file` can be the session `id`: the name of a file of Claude Code, the
/// end of the name of a Codex rollout.
fn named(file: &SessionFile, id: &str) -> bool {
    file.name == id
        || file
            .name
            .strip_suffix(id)
            .is_some_and(|start| start.ends_with('-'))
}
