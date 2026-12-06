//! Durable evidence of steps the local provider reported, with no command text or output.

use std::collections::VecDeque;

use agent_threads::control::{Change, CommandReceipt, CommandResult, RunState, Update};
use agent_threads::drive::DriveEvent;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const MOST: usize = 32;
const MAX_ID: usize = 512;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(in super::super::super) struct Execution {
    turn: Option<u64>,
    revision: u64,
    attempts: VecDeque<Attempt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Attempt {
    key: [u8; 32],
    receipt: CommandReceipt,
}

impl Execution {
    pub(super) fn is_empty(&self) -> bool {
        self.attempts.is_empty()
    }

    pub(in super::super) fn revision(&self) -> u64 {
        self.revision
    }

    pub(in super::super::super) fn receipts(&self) -> Vec<CommandReceipt> {
        self.attempts
            .iter()
            .map(|attempt| attempt.receipt)
            .collect()
    }

    pub(in super::super) fn observe(&mut self, session: Option<&str>, update: &Update) {
        match &update.change {
            Change::Prompt { .. } => self.turn = Some(update.seq),
            Change::State {
                state: RunState::Stopped,
                ..
            }
            | Change::Said {
                event: DriveEvent::TurnEnded { .. },
            } => self.turn = None,
            Change::Said {
                event:
                    DriveEvent::ToolCall {
                        id,
                        name,
                        parent: None,
                        ..
                    },
            } if ["bash", "command", "commandexecution", "shell"]
                .iter()
                .any(|kind| name.eq_ignore_ascii_case(kind)) =>
            {
                if let Some(key) = receipt_key(session, id) {
                    self.observe_attempt(key, update.seq);
                }
            }
            Change::Said {
                event: DriveEvent::ToolOutput { id, failed, .. },
            } => {
                if let Some(key) = receipt_key(session, id) {
                    self.observe_result(key, *failed, update.seq);
                }
            }
            _ => {}
        }
    }

    fn observe_attempt(&mut self, key: [u8; 32], seq: u64) {
        if self.attempts.iter().any(|attempt| attempt.key == key) {
            return;
        }
        if self.attempts.len() == MOST {
            self.attempts.pop_front();
        }
        self.attempts.push_back(Attempt {
            key,
            receipt: CommandReceipt {
                turn: *self.turn.get_or_insert(seq),
                attempt: seq,
                result: CommandResult::EffectsUnconfirmed,
            },
        });
        self.revision = seq;
    }

    fn observe_result(&mut self, key: [u8; 32], failed: bool, seq: u64) {
        let Some(attempt) = self.attempts.iter_mut().find(|attempt| attempt.key == key) else {
            return;
        };
        if attempt.receipt.result != CommandResult::EffectsUnconfirmed {
            return;
        }
        attempt.receipt.result = if failed {
            CommandResult::ReportedFailure
        } else {
            CommandResult::ReportedSuccess
        };
        self.revision = seq;
    }
}

fn receipt_key(session: Option<&str>, id: &str) -> Option<[u8; 32]> {
    let session = session.filter(|session| !session.is_empty() && session.len() <= MAX_ID)?;
    if id.is_empty() || id.len() > MAX_ID {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(u32::try_from(session.len()).ok()?.to_be_bytes());
    hash.update(session);
    hash.update(id);
    Some(hash.finalize().into())
}
