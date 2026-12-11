//! The entries that answer a read of one session (K8 Section 13.2, THR-288): each step of the
//! session file as the normalized change of K8 Section 4.2, with a sequence that stays the same
//! while the file grows, and the page of at most [`MOST_SESSION_ENTRIES`] that one answer holds.
//!
//! Entry `i` of the file has the sequence `2i + 1`; the output of a tool call has `2i + 2`.
//! So the output that comes later never moves a sequence, and the sequences only increase.

use daemon_core::wire::MOST_SESSION_ENTRIES;

use crate::control::Change;
use crate::drive::{DriveEvent, TurnOutcome};
use crate::{Entry, EntryKind, ToolCall};

/// Where a prompt read from a file came from: the person typed it in the program.
pub const FROM_SESSION_FILE: &str = "session file";

/// The changes of `entries`, each with its sequence, in the order of the file.
#[must_use]
pub fn changes(entries: &[Entry]) -> Vec<(i64, Change)> {
    let mut changes = Vec::with_capacity(entries.len());
    for (index, entry) in (0_i64..).zip(entries) {
        let first = index * 2 + 1;
        match &entry.kind {
            EntryKind::Tool(call) => {
                changes.push((first, said(tool_call(call))));
                if let Some(output) = &call.output {
                    changes.push((first + 1, said(tool_output(call, output))));
                }
            }
            other => changes.push((first, step(other))),
        }
    }
    changes
}

fn step(kind: &EntryKind) -> Change {
    match kind {
        EntryKind::Prompt { text, images } => Change::Prompt {
            text: text.clone(),
            source: FROM_SESSION_FILE.to_owned(),
            images: *images,
            files: Vec::new(),
        },
        EntryKind::Reply { text } => said(DriveEvent::Message {
            text: text.clone(),
            parent: None,
        }),
        EntryKind::Reasoning { text } => said(DriveEvent::ReasoningDelta { text: text.clone() }),
        EntryKind::TurnEnd { stopped } => said(DriveEvent::TurnEnded {
            outcome: if *stopped {
                TurnOutcome::Interrupted
            } else {
                TurnOutcome::Completed
            },
            source_turn: None,
            detail: None,
            refused: 0,
        }),
        EntryKind::Compacted => said(DriveEvent::Notice {
            text: "The program made the earlier part of the thread shorter.".to_owned(),
        }),
        EntryKind::Tool(call) => said(tool_call(call)),
    }
}

const fn said(event: DriveEvent) -> Change {
    Change::Said { event }
}

fn tool_call(call: &ToolCall) -> DriveEvent {
    DriveEvent::ToolCall {
        id: call.call.clone(),
        name: call.name.clone(),
        input: call.patch.clone().unwrap_or_else(|| call.input.clone()),
        parent: None,
    }
}

fn tool_output(call: &ToolCall, output: &str) -> DriveEvent {
    DriveEvent::ToolOutput {
        id: call.call.clone(),
        output: output.to_owned(),
        failed: call.failed,
        decided_by: None,
        changed_paths: Vec::new(),
    }
}

/// One answer to a read: the items after `after` (the newest items when `None`), at most
/// [`MOST_SESSION_ENTRIES`], and whether the session has items after the last one given.
/// `items` is in increasing order of sequence, as [`changes`] gives it.
#[must_use]
pub fn page<T>(items: Vec<(i64, T)>, after: Option<i64>) -> (Vec<(i64, T)>, bool) {
    let Some(after) = after else {
        let skip = items.len().saturating_sub(MOST_SESSION_ENTRIES);
        return (items.into_iter().skip(skip).collect(), false);
    };
    let mut later: Vec<_> = items
        .into_iter()
        .skip_while(|(sequence, _)| *sequence <= after)
        .collect();
    let more = later.len() > MOST_SESSION_ENTRIES;
    later.truncate(MOST_SESSION_ENTRIES);
    (later, more)
}
