//! The record of a thread: what the runner writes, so that a runner that starts again has the
//! thread, its open requests and what the person changed (THR-030, TH110).

use agent_threads::control::{Queued, RunState, ThreadRow};
use agent_threads::drive::{ClaudeUsageScope, DriveEvent, Effort, ProgramState};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

use super::super::calls::PreviewRoot;
use super::super::codex::{Changed, Codex};
use super::settings::Asked;
use super::{Driver, Open, Step, Thread, said};

mod workflows;
pub(in super::super) use workflows::Workflows;

/// What the runner writes to its record for a thread.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    shared_provider: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delegated: Option<uuid::Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    preview_root: Option<PreviewRoot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    viewed: Vec<super::super::git::Mark>,
    #[serde(default, skip_serializing_if = "super::Review::is_empty")]
    review: super::Review,
    pub row: ThreadRow,
    pub effort: Option<Effort>,
    pub codex_thread: Option<String>,
    pub codex_turn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_provider: Option<String>,
    /// The session of a program that speaks ACP. The record keeps the name of its first program,
    /// so that a runner of before and after this one reads it.
    #[serde(default, rename = "grok")]
    pub acp: Option<super::super::acp::Saved>,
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
        match &self.driver {
            Driver::Acp(acp) if acp.failed => vec![
                said(DriveEvent::Notice {
                    text: format!(
                        "{} setup was interrupted by a daemon restart. Start a new thread to retry the prompt.",
                        acp.name()
                    ),
                }),
                Step::EndProgram,
            ],
            _ => Vec::new(),
        }
    }

    /// The record of the thread.
    #[must_use]
    pub fn saved(&self) -> Saved {
        let (codex_thread, codex_turn, codex_changed) = match &self.driver {
            Driver::Codex(codex) => (codex.thread.clone(), codex.turn.clone(), codex.changed()),
            Driver::Claude(_) | Driver::Acp(_) => (None, None, Changed::default()),
        };
        Saved {
            shared_provider: self.shared_provider,
            delegated: self.delegated,
            preview_root: self.preview_root,
            viewed: self.viewed.clone(),
            review: self.review.clone(),
            row: self.row.clone(),
            prepared_queue: self.prepared_queue.clone(),
            claude_queue_replay: self.claude_queue_replay,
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
            acp: match &self.driver {
                Driver::Acp(acp) => Some(acp.saved.clone()),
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

    #[must_use]
    pub fn speaks_acp(&self) -> bool {
        matches!(self.driver, Driver::Acp(_))
    }

    /// The name of the program when `line` is an ACP prompt: its reply ID must be on disk before
    /// the holder receives it.
    #[must_use]
    pub fn acp_prompt(&self, line: &str) -> Option<&'static str> {
        let Driver::Acp(acp) = &self.driver else {
            return None;
        };
        serde_json::from_str::<serde_json::Value>(line)
            .is_ok_and(|call| call["method"] == "session/prompt")
            .then(|| acp.name())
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
            Driver::Claude(_) | Driver::Acp(_) => (None, None, None),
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
                Driver::Acp(acp) => Some(&acp.saved),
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
            if saved.row.lineage.is_some() {
                codex.recover_side_chat();
            }
            codex
        });
        let mut thread = Self::new(saved.row, saved.effort, codex);
        thread.shared_provider = saved.shared_provider;
        thread.delegated = saved.delegated;
        if thread.row.lineage.is_none() {
            thread.preview_root = saved.preview_root;
            thread.viewed = saved.viewed;
            thread.review = saved.review;
        }
        thread.row.preview_files = thread.preview_root.is_some();
        thread.local_workflows = saved.local_workflows;
        thread.local_workflows.recovering();
        thread.prepared_queue = saved.prepared_queue;
        thread.claude_queue_replay = saved.claude_queue_replay;
        thread.set_claude_usage_scope(saved.claude_usage_scope);
        thread.claude_price_floor = saved.claude_price_floor;
        thread.recover_prepared_queue();
        if let (Driver::Acp(acp), Some(saved)) = (&mut thread.driver, saved.acp) {
            thread.pending = u32::from(saved.turn.is_some());
            acp.failed = !saved.ready;
            if saved.turn.is_some() && thread.row.state == RunState::Idle {
                thread.row.state = RunState::Working;
            }
            acp.saved = saved;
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
