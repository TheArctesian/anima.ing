//! Start a separate read-only Codex session at a completed turn of a local thread.

use std::time::{Duration, Instant};

use agent_threads::control::{Lineage, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};
use uuid::Uuid;

use super::super::Runner;
use super::super::codex::ForkSource;
use super::super::log::Kind;
use super::super::socket::Caller;
use super::super::thread::Thread;
use super::NewThread;
use crate::threads::wire;

const FORK_DEADLINE: Duration = Duration::from_secs(30);

pub(in crate::threads::runner) struct SideChatStart {
    pub lineage: Lineage,
    pub source: ForkSource,
}

impl Runner {
    pub(in crate::threads::runner) async fn start_side_chat(
        &mut self,
        parent: Uuid,
        turn: String,
        back: Caller,
    ) -> Result<(), Refusal> {
        let parent = self.threads.get(&parent).ok_or(Refusal::UnknownThread)?;
        self.start(side_chat(parent, turn)?, back).await
    }

    pub(in crate::threads::runner) async fn side_chat_began(&mut self, id: Uuid, back: Caller) {
        let Some(thread) = self.threads.get_mut(&id) else {
            self.answer_call(&back, Some(id), refused());
            return;
        };
        let steps = thread.begin_side_chat();
        self.opening_side_chats.insert(id, (Instant::now(), back));
        let _ = self.apply(id, steps).await;
    }

    pub(in crate::threads::runner) async fn side_chat_ready(&mut self, id: Uuid) -> bool {
        let Some((_, back)) = self.opening_side_chats.remove(&id) else {
            return false;
        };
        let folder = self
            .threads
            .get(&id)
            .map(|thread| thread.row.folder.clone());
        let writable = self
            .threads
            .get(&id)
            .is_some_and(|thread| thread.row.writable_fork.is_some());
        if let Some(folder) = folder.filter(|_| {
            if writable && !self.selected_forks.finish(id) {
                return false;
            }
            self.written()
        }) {
            if writable {
                self.note(Kind::Start, Some(id), "writable fork started");
                let fork = agent_threads::control::selected_fork::Outcome::Ready { child: id };
                self.answer_call(&back, Some(id), Outcome::SelectedFork { fork });
            } else {
                self.note(Kind::Start, Some(id), "side chat started");
                self.answer_call(&back, Some(id), Outcome::Started { thread: id, folder });
            }
            true
        } else {
            if writable {
                self.selected_forks.lose_receipt(id);
                self.fail_selected_fork(id);
            }
            self.answer_call(&back, Some(id), refused());
            if let Some(thread) = self.threads.get_mut(&id) {
                thread.reject_side_chat();
            }
            self.command(wire::Action::Stop {
                thread: id.to_string(),
            })
            .await;
            false
        }
    }

    pub(in crate::threads::runner) async fn expire_side_chats(&mut self) {
        let stale: Vec<_> = self
            .opening_side_chats
            .iter()
            .filter_map(|(id, (opening, _))| (opening.elapsed() > FORK_DEADLINE).then_some(*id))
            .collect();
        for id in stale {
            self.side_chat_ended(id);
            if let Some(thread) = self.threads.get_mut(&id) {
                thread.reject_side_chat();
            }
            self.command(wire::Action::Stop {
                thread: id.to_string(),
            })
            .await;
        }
    }

    pub(in crate::threads::runner) fn side_chat_ended(&mut self, id: Uuid) {
        if let Some((_, back)) = self.opening_side_chats.remove(&id) {
            self.fail_selected_fork(id);
            self.answer_call(&back, Some(id), refused());
        }
    }
}

fn side_chat(parent: &Thread, turn: String) -> Result<NewThread, Refusal> {
    let source = parent
        .fork_source(&turn)
        .ok_or_else(side_chat_unavailable)?;
    let lineage = Lineage {
        parent: parent.row.id,
        source_turn: turn,
    };
    Ok(NewThread {
        managed_id: None,
        delegation: None,
        side_chat: Some(SideChatStart {
            lineage,
            source: source.clone(),
        }),
        writable_fork: None,
        side_chat_capable: true,
        program: Program::Codex,
        provider_address: None,
        folder: parent.row.folder.clone(),
        mode: Mode::Plan,
        model: Some(source.model.as_str().to_owned()),
        effort: None,
        speed: None,
        prompt: String::new(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: None,
    })
}

fn side_chat_unavailable() -> Refusal {
    Refusal::CannotChange {
        said:
            "Choose a completed turn from a local Codex thread that has a known model and provider."
                .into(),
    }
}

fn refused() -> Outcome {
    Outcome::Refused {
        why: Refusal::CannotChange {
            said: "The runner could not verify and save this read-only side chat.".into(),
        },
    }
}
