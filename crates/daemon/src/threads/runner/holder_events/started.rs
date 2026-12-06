//! The answer of the holder to the start of a program: the first prompt goes to it, with the
//! files of its draft (TH111).

use agent_threads::control::{Outcome, Refusal, RunState};
use uuid::Uuid;

use super::super::log::Kind;
use super::super::socket::Caller;
use super::super::{Runner, Waits};
use super::refused;
use crate::threads::wire::Outcome as HolderOutcome;

impl Runner {
    /// The starts whose answer the old link lost: a program that the holder holds began; one
    /// that it does not hold is refused.
    pub(super) async fn settle_starts(&mut self) {
        let starts: Vec<u64> = self
            .waits
            .for_holder(self.link.origin())
            .filter(|(_, waits)| matches!(waits, Waits::Start { .. }))
            .map(|(command, _)| command)
            .collect();
        for command in starts {
            let Some(Waits::Start {
                thread,
                back,
                prompt,
                files,
            }) = self.waits.take(command, self.link.origin())
            else {
                continue;
            };
            let running = self
                .threads
                .get(&thread)
                .is_some_and(|thread| thread.row.state != RunState::Stopped);
            let result = if running {
                self.began(thread, (&prompt, &files, &back)).await
            } else {
                self.threads.remove(&thread);
                self.attached.give_back(thread);
                // The launcher lets go of the seat of the thread at once.
                self.rights_now();
                self.finish_child(
                    thread,
                    agent_threads::control::delegation::StartState::Refused,
                );
                Some(refused(Refusal::Holder))
            };
            if let Some(result) = result {
                self.answer_late(Some(&back), Some(thread), result);
            }
        }
    }

    /// The program of a new thread runs: its first prompt goes to it.
    pub(super) async fn began(
        &mut self,
        id: Uuid,
        first: (&str, &[Uuid], &Caller),
    ) -> Option<Outcome> {
        let (prompt, files, back) = first;
        if self
            .threads
            .get(&id)
            .is_none_or(|thread| thread.row.state == RunState::Stopped)
        {
            self.attached.give_back(id);
            return Some(refused(Refusal::NotRunning));
        }
        let prompt = self.first_prompt(id, prompt, files);
        let Some(thread) = self.threads.get_mut(&id) else {
            return Some(refused(Refusal::Holder));
        };
        let steps = thread.begin_with(&prompt);
        let folder = thread.row.folder.clone();
        let relayed = thread.row.provider_address.is_some();
        if relayed {
            self.note(Kind::Relay, Some(id), "pass-through started");
            self.publish(id, agent_threads::control::Change::Said {
                event: agent_threads::drive::DriveEvent::Notice {
                    text: "This thread uses the local model relay in pass-through. Nothing is shortened.".to_owned(),
                },
            });
        }
        self.note(Kind::Start, Some(id), "started");
        let delegated = self.delegated_starts.owner_of(id).is_some();
        if delegated {
            self.await_delegated_brief(id, &prompt.text, back);
        }
        let went = self.apply(id, steps).await.is_ok();
        let taken = if prompt.attachments.is_empty() {
            &[]
        } else {
            files
        };
        self.first_files_went(id, taken, went);
        self.save();
        if delegated {
            if !went {
                self.delegated_brief_unconfirmed(id);
            }
            return None;
        }
        Some(Outcome::Started { thread: id, folder })
    }

    pub(super) async fn start_done(
        &mut self,
        id: Uuid,
        first: (&str, &[Uuid], &Caller),
        outcome: &HolderOutcome,
    ) -> Option<Outcome> {
        let (prompt, files, back) = first;
        if let HolderOutcome::Started { pid } = outcome
            && let Some(thread) = self.threads.get_mut(&id)
        {
            thread.receipt_process(Some(*pid));
        }
        if matches!(outcome, HolderOutcome::Refused { .. }) {
            self.finish_child(id, agent_threads::control::delegation::StartState::Refused);
            self.fail_selected_fork(id);
            self.revoke_tree_mcp(id);
            self.threads.remove(&id);
            self.attached.give_back(id);
            // The launcher lets go of the seat of the thread at once.
            self.rights_now();
            Some(match outcome {
                HolderOutcome::Refused { why: crate::threads::wire::Refusal::RelayFailed } => refused(Refusal::ProviderAddress {
                    said: "The local model relay could not start. No agent was started.".to_owned(),
                }),
                HolderOutcome::Refused { why: crate::threads::wire::Refusal::ProviderConflict } => refused(Refusal::ProviderAddress {
                    said: "Claude Code settings set ANTHROPIC_BASE_URL or could not be checked. Remove the conflicting setting before using the relay.".to_owned(),
                }),
                _ => refused(Refusal::Holder),
            })
        } else if self.threads.get(&id).is_some_and(|thread| {
            thread.row.lineage.is_some() || thread.row.writable_fork.is_some()
        }) {
            self.side_chat_began(id, back.clone()).await;
            None
        } else {
            self.began(id, (prompt, files, back)).await
        }
    }
}
