//! The thread of one run as the runner sends it (K12 Sections 5.2 and 7.3; R-NEW-botruns): each
//! event of the program becomes one entry of K8 Section 4.2, with contiguous sequences from 1, and
//! travels in a frame `events` with the summary of the thread. The entries that the hub did not
//! acknowledge stay here, at most 4 MiB for each run; when they are full the run stops with
//! `buffer_full`. Pure: the time is a parameter.
//!
//! An entry is the change of the daemon (`agent_threads::control::Change`): the account, the
//! replies to the runner and the lists of models and commands are not part of a thread. Each text
//! is redacted, and an entry over 32 KiB becomes `omitted`, as on a node.

use std::collections::VecDeque;

use agent_threads::{
    control::Change,
    drive::{DriveEvent, ProgramState},
};
use anima_runner_channel::message::{Program, from_runner::Events};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The most bytes of the entries that wait for their acknowledgement (K12 Section 7.3).
pub const HELD_MOST: usize = 4 * 1024 * 1024;
/// The most bytes of one entry (K12 Section 5.2).
pub const ENTRY_MOST: usize = 32 * 1024;
/// The title of the thread of a run of a bot.
const TITLE: &str = "Bot run";

/// The entries that the hub did not acknowledge are over [`HELD_MOST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the events of the run wait for the hub over 4 MiB")]
pub struct BufferFull;

/// The thread of one run.
pub struct Transcript {
    run: Uuid,
    program: Program,
    started_at: DateTime<Utc>,
    state: &'static str,
    revision: i64,
    sequence: u64,
    /// The sequence and the size of each entry that waits for its acknowledgement.
    held: VecDeque<(u64, usize)>,
    held_bytes: usize,
}

impl Transcript {
    #[must_use]
    pub fn new(run: Uuid, program: Program, now: DateTime<Utc>) -> Self {
        Self {
            run,
            program,
            started_at: now,
            state: "starting",
            revision: 0,
            sequence: 0,
            held: VecDeque::new(),
            held_bytes: 0,
        }
    }

    /// The frame of `event` at `now`, after the hub acknowledged each entry up to `acked`;
    /// `None` for an event that is not part of a thread.
    ///
    /// # Errors
    /// [`BufferFull`] when the entries that wait would be over [`HELD_MOST`].
    pub fn record(
        &mut self,
        event: DriveEvent,
        acked: u64,
        now: DateTime<Utc>,
    ) -> Result<Option<Events>, BufferFull> {
        if let DriveEvent::State { state } = &event {
            self.state = summary_state(*state);
        }
        let Some(entry) = entry(event) else {
            return Ok(None);
        };
        self.push(entry, acked, now).map(Some)
    }

    /// The last frame: the state `stopped`.
    ///
    /// # Errors
    /// As [`Transcript::record`].
    pub fn ended(&mut self, acked: u64, now: DateTime<Utc>) -> Result<Events, BufferFull> {
        self.state = "stopped";
        self.push(json!({"change": "state", "state": "stopped"}), acked, now)
    }

    fn push(&mut self, entry: Value, acked: u64, now: DateTime<Utc>) -> Result<Events, BufferFull> {
        while self
            .held
            .front()
            .is_some_and(|(sequence, _)| *sequence <= acked)
        {
            let (_, size) = self.held.pop_front().unwrap_or_default();
            self.held_bytes -= size;
        }
        let size = serde_json::to_vec(&entry).map_or(ENTRY_MOST, |bytes| bytes.len());
        if self.held_bytes + size > HELD_MOST {
            return Err(BufferFull);
        }
        self.sequence += 1;
        self.revision += 1;
        self.held.push_back((self.sequence, size));
        self.held_bytes += size;
        Ok(Events {
            run: self.run,
            sequence: self.sequence,
            summary: self.summary(now),
            entries: vec![Value::Object(Map::from_iter([
                ("sequence".to_owned(), Value::from(self.sequence)),
                ("content".to_owned(), entry),
            ]))],
        })
    }

    fn summary(&self, now: DateTime<Utc>) -> Value {
        let time = |at: DateTime<Utc>| at.to_rfc3339_opts(SecondsFormat::Millis, true);
        json!({
            "runnerId": self.run,
            "program": self.program.as_str(),
            "state": self.state,
            "title": TITLE,
            "startedAt": time(self.started_at),
            "activityAt": time(now.max(self.started_at)),
            "revision": self.revision,
        })
    }
}

const fn summary_state(state: ProgramState) -> &'static str {
    match state {
        ProgramState::Working => "working",
        ProgramState::NeedsAnswer => "needs_you",
        ProgramState::Idle => "idle",
    }
}

/// The entry of one event, redacted, or `None` for an event that is not part of a thread.
#[must_use]
pub fn entry(event: DriveEvent) -> Option<Value> {
    let mut value = match event {
        DriveEvent::State { state } => json!({"change": "state", "state": summary_state(state)}),
        DriveEvent::Account { .. }
        | DriveEvent::Reply { .. }
        | DriveEvent::Models { .. }
        | DriveEvent::Commands { .. } => return None,
        event => serde_json::to_value(Change::Said { event }).ok()?,
    };
    redact(&mut value);
    let fits = serde_json::to_vec(&value).is_ok_and(|bytes| bytes.len() <= ENTRY_MOST);
    Some(if fits {
        value
    } else {
        json!({"change": "omitted", "reason": "entry_size"})
    })
}

fn redact(value: &mut Value) {
    match value {
        Value::String(text) => {
            text.retain(|character| character != '\0');
            *text = redaction::redact_document(text);
        }
        Value::Array(rows) => rows.iter_mut().for_each(redact),
        Value::Object(fields) => {
            fields.retain(|key, _| !key.contains('\0'));
            fields.values_mut().for_each(redact);
        }
        _ => (),
    }
}
