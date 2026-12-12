//! TH21, THR-043, THR-045. Provider files cannot reconstruct the runner sequence
//! used by the upload cursor. Keep only the redacted conversation, never actions.
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, SystemTime};

use agent_threads::control::{Change, ThreadRow, Update};
use agent_threads::drive::DriveEvent;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Thread;
use crate::config::{home::Home, private_file};
use crate::runtime::thread_sync::remote_publishable;

const MAX_BYTES: usize = 1024 * 1024;
const MAX_LINES: usize = 384;
const LIFETIME: Duration = Duration::from_hours(30 * 24);

#[derive(Serialize, Deserialize)]
struct History {
    thread: Uuid,
    consent: SystemTime,
    lines: Vec<Line>,
}

#[derive(Serialize, Deserialize)]
struct Line {
    seq: u64,
    body: Body,
}

#[derive(Serialize, Deserialize)]
enum Body {
    Prompt(String),
    Reply(String),
}

impl Body {
    fn from_change(change: &Change) -> Option<Self> {
        match change {
            Change::Prompt { text, .. } => Some(Self::Prompt(clean(text)?)),
            Change::Said {
                event: DriveEvent::Message { text, parent: None },
            } => Some(Self::Reply(clean(text)?)),
            _ => None,
        }
    }

    fn change(self) -> Change {
        match self {
            Self::Prompt(text) => Change::Prompt {
                text,
                source: "runner".to_owned(),
                images: 0,
                files: Vec::new(),
            },
            Self::Reply(text) => Change::Said {
                event: DriveEvent::Message { text, parent: None },
            },
        }
    }
}

fn clean(text: &str) -> Option<String> {
    let text = redaction::redact_document(&text.replace('\0', ""));
    (text.len() <= daemon_core::wire::MAX_THREAD_ENTRY).then_some(text)
}

fn name(id: Uuid) -> String {
    format!("conversation-{id}.json")
}

fn consent(dir: &Path, row: &ThreadRow) -> Option<SystemTime> {
    let home = Home::at(dir.parent()?.to_owned());
    let since = home
        .dir()
        .join("thread-sync.json")
        .symlink_metadata()
        .ok()?;
    if !since.is_file() || !remote_publishable(&home, row) {
        return None;
    }
    since.modified().ok()
}

fn fresh(dir: &Path, id: Uuid, since: SystemTime) -> bool {
    let Ok(meta) = dir.join(name(id)).symlink_metadata() else {
        return false;
    };
    meta.is_file()
        && meta
            .modified()
            .is_ok_and(|time| time >= since && time.elapsed().is_ok_and(|age| age < LIFETIME))
}

fn load(dir: &Path, id: Uuid, since: SystemTime) -> Option<History> {
    if !fresh(dir, id, since) {
        return None;
    }
    let bytes = private_file::read_within(&dir.join(name(id)), MAX_BYTES).ok()??;
    let saved: History = serde_json::from_slice(&bytes).ok()?;
    let valid = saved.thread == id
        && saved.consent == since
        && saved.lines.len() <= MAX_LINES
        && saved
            .lines
            .iter()
            .all(|l| (1..(1_u64 << 53)).contains(&l.seq))
        && saved.lines.windows(2).all(|pair| pair[0].seq < pair[1].seq);
    valid.then_some(saved)
}

impl History {
    fn encode(&mut self, line: Line) -> Option<Vec<u8>> {
        self.lines.push(line);
        let trim = self.lines.len().saturating_sub(MAX_LINES);
        self.lines.drain(..trim);
        loop {
            let bytes = serde_json::to_vec(self).ok()?;
            if bytes.len() <= MAX_BYTES {
                return Some(bytes);
            }
            // Make room in batches on a long thread with large answers.
            let count = self.lines.len().div_ceil(8);
            self.lines.drain(..count);
            if self.lines.is_empty() {
                return None;
            }
        }
    }
}

pub(in crate::threads::runner) fn capture(dir: &Path, row: &ThreadRow, update: &Update) {
    let Some(body) = Body::from_change(&update.change) else {
        return;
    };
    let Some(since) = consent(dir, row) else {
        forget(dir, row.id);
        return;
    };
    let mut history = load(dir, row.id, since).unwrap_or_else(|| History {
        thread: row.id,
        consent: since,
        lines: Vec::new(),
    });
    let Some(bytes) = history.encode(Line {
        seq: update.seq,
        body,
    }) else {
        return;
    };
    if consent(dir, row) != Some(since) {
        forget(dir, row.id);
    } else if private_file::write(dir, &name(row.id), &bytes).is_err() {
        tracing::warn!("could not save local Code history");
    }
}

pub(in crate::threads::runner) fn restore(dir: &Path, thread: &mut Thread) {
    let id = thread.row.id;
    if !dir.join(name(id)).exists() {
        return;
    }
    let Some(history) = consent(dir, &thread.row).and_then(|since| load(dir, id, since)) else {
        forget(dir, id);
        return;
    };
    for line in history.lines {
        thread.restore_message(
            &Update {
                thread: id,
                seq: line.seq,
                change: line.body.change(),
            },
            history.consent,
        );
    }
}

pub(in crate::threads::runner) fn forget(dir: &Path, id: Uuid) {
    if let Err(error) = std::fs::remove_file(dir.join(name(id)))
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("could not remove local Code history");
    }
}

pub(in crate::threads::runner) fn prune(dir: &Path, threads: &mut BTreeMap<Uuid, Thread>) {
    for (id, thread) in threads.iter_mut() {
        if thread.restored.is_some() {
            let valid = consent(dir, &thread.row).filter(|since| fresh(dir, *id, *since));
            thread.check_restored(valid);
        }
    }
    let Ok(files) = std::fs::read_dir(dir) else {
        return;
    };
    for file in files.flatten() {
        let name = file.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_prefix("conversation-"))
            .and_then(|s| s.strip_suffix(".json"))
            .and_then(|s| s.parse::<Uuid>().ok())
        else {
            continue;
        };
        let allowed = threads.get(&id).and_then(|t| consent(dir, &t.row));
        if !allowed.is_some_and(|since| fresh(dir, id, since)) {
            forget(dir, id);
        }
    }
}

#[cfg(test)]
mod tests;
