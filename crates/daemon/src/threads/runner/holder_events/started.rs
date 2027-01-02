//! The answer of the holder to the start of a program: the first prompt goes to it, with the
//! files of its draft (TH111).

use agent_threads::control::{ListingChange, Outcome, Refusal, RunState};
use uuid::Uuid;

use super::super::Runner;
use super::super::log::Kind;
use super::super::socket::Caller;
use super::super::thread::Thread;
use super::refused;
use crate::threads::wire::Outcome as HolderOutcome;

impl Runner {
    /// The program of a new thread runs: its first prompt goes to it.
    pub(super) async fn began(&mut self, id: Uuid, prompt: &str, files: &[Uuid]) -> Outcome {
        if self
            .threads
            .get(&id)
            .is_none_or(|thread| thread.row.state == RunState::Stopped)
        {
            self.attached.give_back(id);
            self.again.remove(&id);
            return refused(Refusal::NotRunning);
        }
        let again = self.again.remove(&id);
        let mut moved = true;
        let prompt = match &again {
            Some(again) => {
                let mut prompt = again.prompt.clone();
                moved = self.attached.hand_over((again.thread, id), &mut prompt);
                prompt
            }
            None => self.first_prompt(id, prompt, files),
        };
        let Some(thread) = self.threads.get_mut(&id) else {
            return refused(Refusal::Holder);
        };
        let steps = thread.begin_with(&prompt);
        let folder = thread.row.folder.clone();
        if thread.row.uses_local_model() {
            let codex = thread.row.program == agent_threads::drive::Program::Codex;
            self.publish(id, agent_threads::control::Change::Said {
                event: agent_threads::drive::DriveEvent::Notice {
                    text: if codex {"Local model via Codex. The runtime must support Responses tool calls."}else{"Local model via Claude Code. Anthropic does not support this configuration. Updates may break it."}.to_owned(),
                },
            });
        } else if thread.row.provider_address.is_some() {
            self.note(Kind::Relay, Some(id), "pass-through started");
            self.publish(id, agent_threads::control::Change::Said {
                event: agent_threads::drive::DriveEvent::Notice {
                    text: "This thread uses the local model relay in pass-through. Nothing is shortened.".to_owned(),
                },
            });
        }
        self.note(Kind::Start, Some(id), "started");
        let went = self.apply(id, steps).await.is_ok();
        let taken = if prompt.attachments.is_empty() {
            &[]
        } else {
            files
        };
        self.first_files_went(id, taken, went);
        if let Some(again) = again {
            self.sent_again(again.thread, moved).await;
        }
        self.save();
        Outcome::Started { thread: id, folder }
    }

    /// The prompt of the stopped `old` is in a new thread. The old row goes with its files, so it
    /// stays when a file could not move; then it has no prompt to send any more.
    async fn sent_again(&mut self, old: Uuid, moved: bool) {
        let Some(row) = self.threads.get_mut(&old).map(Thread::sent_elsewhere) else {
            return;
        };
        if moved {
            // A refusal leaves the row, which the clients get below.
            let _ = self.change_listing(old, &ListingChange::Remove);
        }
        if self.threads.contains_key(&old) {
            let _ = self.apply(old, vec![row]).await;
        }
    }

    pub(super) async fn start_done(
        &mut self,
        id: Uuid,
        first: (&str, &[Uuid], &Caller),
        outcome: &HolderOutcome,
    ) -> Option<Outcome> {
        let (prompt, files, back) = first;
        if matches!(outcome, HolderOutcome::Refused { .. }) {
            self.revoke_thread_mcp(id);
            self.threads.remove(&id);
            self.again.remove(&id);
            self.attached.give_back(id);
            // The launcher lets go of the seat of the thread at once.
            self.rights_now();
            Some(match outcome {
                HolderOutcome::Refused { why: crate::threads::wire::Refusal::RelayFailed } => refused(Refusal::ProviderAddress {
                    said: "The local model relay could not start. No agent was started.".to_owned(),
                }),
                HolderOutcome::Refused { why: crate::threads::wire::Refusal::ProviderConflict } => refused(Refusal::ProviderAddress {
                    said: "Check Claude Code settings for ANTHROPIC_BASE_URL or another provider override. The runner could not confirm a safe route.".to_owned(),
                }),
                _ => refused(Refusal::Holder),
            })
        } else if self
            .threads
            .get(&id)
            .is_some_and(|thread| thread.row.lineage.is_some())
        {
            self.side_chat_began(id, back.clone()).await;
            None
        } else {
            Some(self.began(id, prompt, files).await)
        }
    }
}
