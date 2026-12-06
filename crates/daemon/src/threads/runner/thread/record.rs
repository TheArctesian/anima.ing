//! The record of a thread: what the runner writes, so that a runner that starts again has the
//! thread, its open requests and what the person changed (THR-030, TH110).

use agent_threads::control::{Queued, RunState, ThreadRow};
use agent_threads::drive::{ClaudeUsageScope, DriveEvent, Effort, ProgramState};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

use super::super::calls::PreviewRoot;
use super::super::codex::{Changed, Codex};
use super::super::git::WorkspaceRoot;
use super::settings::Asked;
use super::{Driver, Open, Step, Thread, said};

mod execution;
mod workflows;

pub(in super::super) use execution::Execution;
pub(in super::super) use workflows::Workflows;

/// What the runner writes to its record for a thread.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    preview_root: Option<PreviewRoot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    workspace_roots: Vec<WorkspaceRoot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    viewed: Vec<super::super::git::Mark>,
    #[serde(default, skip_serializing_if = "super::Review::is_empty")]
    review: super::Review,
    #[serde(default, skip_serializing_if = "Execution::is_empty")]
    execution: Execution,
    pub row: ThreadRow,
    pub effort: Option<Effort>,
    pub codex_thread: Option<String>,
    pub codex_turn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_provider: Option<String>,
    #[serde(default)]
    pub grok: Option<super::super::grok::Saved>,
    /// What the person changed of a Codex thread after its start (TH110).
    #[serde(default)]
    pub codex_changed: Changed,
    /// The changes of the person that the program did not take yet (TH110).
    #[serde(default)]
    pub asked: Asked,
    /// The open requests: the ID of the runner and the line of the program.
    pub open: Vec<(Uuid, String)>,
    /// The open requests whose answer went to the holder: after a restart they close, so that
    /// the program never gets a second answer (THR-030).
    #[serde(default)]
    pub answering: Vec<Uuid>,
    /// The number of the last update, so that a client that watches across a restart of the
    /// runner never takes a new update for an old one.
    #[serde(default)]
    pub seq: u64,
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    pub codex_turns: VecDeque<String>,
    #[serde(default, skip_serializing_if = "Workflows::is_empty")]
    local_workflows: Workflows,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prepared_queue: Vec<Queued>,
    #[serde(default)]
    pub claude_queue_replay: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    claude_queue_receipts: Option<super::queue_receipt::ClaudeReceipts>,
    #[serde(default, skip_serializing_if = "ClaudeUsageScope::disabled")]
    claude_usage_scope: ClaudeUsageScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    claude_price_floor: Option<f64>,
}

impl Thread {
    /// An interrupted setup cannot safely replay the original prompt after a restart.
    #[must_use]
    pub fn recovered(&self) -> Vec<Step> {
        if self.waiting_for_side_chat() {
            return vec![Step::EndProgram];
        }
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
            preview_root: self.preview_root,
            workspace_roots: self.workspace_roots().to_vec(),
            viewed: self.viewed.clone(),
            review: self.review.clone(),
            row: self.row.clone(),
            execution: self.execution.clone(),
            prepared_queue: self.prepared_queue.clone(),
            claude_queue_replay: self.claude_queue_replay,
            claude_queue_receipts: self.saved_claude_receipts(),
            claude_usage_scope: self.claude_usage_scope(),
            claude_price_floor: self.claude_price_floor,
            effort: self.row.effort,
            codex_thread,
            codex_turn,
            codex_changed,
            codex_provider: match &self.driver {
                Driver::Codex(codex) => codex.model_provider.clone(),
                _ => None,
            },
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
            codex_turns: self.codex_turns.clone(),
            local_workflows: self.local_workflows.clone(),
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
            &self.codex_turns,
            match &self.driver {
                Driver::Codex(codex) => codex.model_provider.as_deref(),
                _ => None,
            },
            self.row
                .queued
                .iter()
                .map(|queued| queued.id)
                .collect::<Vec<_>>(),
            self.prepared_queue
                .iter()
                .map(|queued| queued.id)
                .collect::<Vec<_>>(),
            self.claude_usage_scope(),
            self.claude_price_floor,
            self.execution.revision(),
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
        let codex = codex.map(|codex| {
            let mut codex = codex.known(saved.codex_thread, saved.codex_turn, saved.codex_changed);
            codex.model_provider = saved.codex_provider;
            codex.set_workspace_roots(saved.workspace_roots);
            if saved.row.lineage.is_some() {
                codex.recover_side_chat();
            } else if saved.row.writable_fork.is_some() {
                codex.recover_writable_fork();
            }
            codex
        });
        let mut thread = Self::new(saved.row, saved.effort, codex);
        if thread.row.lineage.is_none() {
            thread.preview_root = saved.preview_root;
            thread.viewed = saved.viewed;
            thread.review = saved.review;
        }
        thread.row.preview_files = thread.preview_root.is_some();
        thread.local_workflows = saved.local_workflows;
        thread.local_workflows.recovering();
        thread.execution = saved.execution;
        thread.prepared_queue = saved.prepared_queue;
        thread.claude_queue_replay = saved.claude_queue_replay;
        thread.set_claude_usage_scope(saved.claude_usage_scope);
        thread.claude_price_floor = saved.claude_price_floor;
        thread.recover_prepared_queue();
        thread.restore_claude_receipts(saved.claude_queue_receipts);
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
        thread.codex_turns = saved.codex_turns;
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
