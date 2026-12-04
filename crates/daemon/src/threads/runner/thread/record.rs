//! The record of a thread: what the runner writes, so that a runner that starts again has the
//! thread, its open requests and what the person changed (THR-030, TH110).

use agent_threads::control::{RunState, ThreadRow};
use agent_threads::drive::{DriveEvent, ProgramState};
use uuid::Uuid;

use super::super::codex::{Changed, Codex};
use super::{Driver, Open, Saved, Step, Thread, said};

impl Thread {
    /// An interrupted setup cannot safely replay the original prompt after a restart.
    #[must_use]
    pub fn recovered(&self) -> Vec<Step> {
        if matches!(&self.driver, Driver::Grok(grok) if grok.failed) {
            vec![said(DriveEvent::Notice { text: "Grok setup was interrupted by a daemon restart. Start a new thread to retry the prompt.".into() }), Step::EndProgram]
        } else {
            Vec::new()
        }
    }

    /// The record of the thread.
    #[must_use]
    pub fn saved(&self) -> Saved {
        let (codex_thread, codex_turn, codex_changed) = match &self.driver {
            Driver::Codex(codex) => (codex.thread.clone(), codex.turn.clone(), codex.changed()),
            Driver::Claude(_) | Driver::Grok(_) => (None, None, Changed::default()),
        };
        Saved {
            row: self.row.clone(),
            prepared_queue: self.prepared_queue.clone(),
            claude_queue_replay: self.claude_queue_replay,
            effort: self.row.effort,
            codex_thread,
            codex_turn,
            codex_changed,
            grok: match &self.driver {
                Driver::Grok(grok) => Some(grok.saved.clone()),
                _ => None,
            },
            open: self
                .open
                .iter()
                .map(|(id, open)| (*id, open.line.clone()))
                .collect(),
            seq: self.seq,
            asked: self.asked.clone(),
            answering: self
                .open
                .iter()
                .filter(|(_, open)| open.answering)
                .map(|(id, _)| *id)
                .collect(),
        }
    }

    /// Whether `line` is the `turn/start` of a turn of Codex that leaves the profile of the
    /// folder of Anima (THR-041): the record must say so before the line goes.
    #[must_use]
    pub fn leaves_with(&self, line: &str) -> bool {
        matches!(&self.driver, Driver::Codex(codex) if codex.leaving_line(line).is_some())
    }

    /// A Grok prompt must have its reply ID on disk before the holder receives it.
    #[must_use]
    pub fn grok_prompt(&self, line: &str) -> bool {
        matches!(self.driver, Driver::Grok(_))
            && serde_json::from_str::<serde_json::Value>(line)
                .is_ok_and(|call| call["method"] == "session/prompt")
    }

    /// What the record holds of this thread but the lines of its requests: when it does not
    /// change, the record need not be written again.
    #[must_use]
    pub fn record_key(&self) -> String {
        let (codex_thread, codex_turn, codex_changed) = match &self.driver {
            Driver::Codex(codex) => (
                codex.thread.as_deref(),
                codex.turn.as_deref(),
                Some(codex.changed()),
            ),
            Driver::Claude(_) | Driver::Grok(_) => (None, None, None),
        };
        let open: Vec<(&Uuid, bool)> = self
            .open
            .iter()
            .map(|(id, open)| (id, open.answering))
            .collect();
        serde_json::to_string(&(
            &self.recorded_row(),
            codex_thread,
            codex_turn,
            codex_changed,
            match &self.driver {
                Driver::Grok(grok) => Some(&grok.saved),
                _ => None,
            },
            open,
            self.row
                .queued
                .iter()
                .map(|queued| queued.id)
                .collect::<Vec<_>>(),
            self.prepared_queue
                .iter()
                .map(|queued| queued.id)
                .collect::<Vec<_>>(),
        ))
        .unwrap_or_default()
    }

    /// The row used for change detection. Queue mutations write their own record.
    fn recorded_row(&self) -> ThreadRow {
        ThreadRow {
            queued: Vec::new(),
            ..self.row.clone()
        }
    }

    /// A thread from its record, after a start of the runner; its open requests are read again
    /// from their lines and keep their IDs.
    #[must_use]
    pub fn restore(saved: Saved, codex: Option<Codex>) -> Self {
        let codex = codex
            .map(|codex| codex.known(saved.codex_thread, saved.codex_turn, saved.codex_changed));
        let mut thread = Self::new(saved.row, saved.effort, codex);
        thread.prepared_queue = saved.prepared_queue;
        thread.claude_queue_replay = saved.claude_queue_replay;
        thread.recover_prepared_queue();
        if let (Driver::Grok(grok), Some(saved)) = (&mut thread.driver, saved.grok) {
            thread.pending = u32::from(saved.turn.is_some());
            grok.failed = !saved.ready;
            if saved.turn.is_some() && thread.row.state == RunState::Idle {
                thread.row.state = RunState::Working;
            }
            grok.saved = saved;
        }
        // What the program last said stays true until it says more (THR-085).
        thread.program = match thread.row.state {
            RunState::Idle => Some(ProgramState::Idle),
            RunState::Working | RunState::NeedsYou => Some(ProgramState::Working),
            RunState::Starting | RunState::Stopped | RunState::Unknown => None,
        };
        thread.held = thread.row.state != RunState::Stopped;
        thread.seq = saved.seq;
        thread.asked = saved.asked;
        for (id, line) in saved.open {
            let events = thread.decode(line.as_bytes());
            if let Some(DriveEvent::Request(request)) = events.into_iter().next() {
                thread.open.insert(
                    id,
                    Open {
                        request,
                        line,
                        answering: saved.answering.contains(&id),
                    },
                );
            }
        }
        thread
    }
}
