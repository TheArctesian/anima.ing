//! The private operator action binds an exact completed turn, checkpoint and destination.

use agent_threads::control::{Change, Lineage, Outcome, Refusal, selected_fork};
use agent_threads::drive::{DriveEvent, Mode, Program, TurnOutcome};
use uuid::Uuid;

use super::{Caller, NewThread, Runner};
use crate::threads::runner::selected_forks::{ForkStart, unavailable};

impl Runner {
    pub(super) async fn selected_fork_call(
        &mut self,
        parent: Uuid,
        action: selected_fork::Action,
        back: Caller,
    ) -> Option<Outcome> {
        use selected_fork::Action;
        let result = match action {
            Action::Prepare { checkpoint } => self.prepare_selected_fork(parent, checkpoint),
            Action::Status { ticket } => Ok(self.selected_forks.status(parent, ticket)),
            Action::Run { ticket } => {
                let Some(start) = self.selected_forks.consume(parent, ticket) else {
                    return Some(answer(self.selected_forks.status(parent, ticket)));
                };
                if self.written() {
                    if let Err(why) = Box::pin(self.start(new_thread(start), back)).await {
                        self.fail_selected_fork(ticket);
                        return Some(Outcome::Refused { why });
                    }
                    return None;
                }
                self.fail_selected_fork(ticket);
                Ok(selected_fork::Outcome::Unconfirmed { child: ticket })
            }
        };
        Some(result.map_or_else(|why| Outcome::Refused { why }, answer))
    }

    fn prepare_selected_fork(
        &mut self,
        parent: Uuid,
        checkpoint: selected_fork::Checkpoint,
    ) -> Result<selected_fork::Outcome, Refusal> {
        let row = self.threads.get(&parent).ok_or(Refusal::UnknownThread)?;
        if !row.row.writable_fork_capable
            || !row.workspace_roots().is_empty()
            || !matches!(checkpoint.commit.len(), 40 | 64)
            || !checkpoint
                .commit
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(unavailable());
        }
        let completed = row.kept().any(|update| {
            update.seq == checkpoint.turn_end
                && matches!(
                    &update.change, Change::Said { event: DriveEvent::TurnEnded {
                        outcome: TurnOutcome::Completed, source_turn: Some(turn), ..
                    }} if turn == &checkpoint.source_turn
                )
        });
        if !completed {
            return Err(unavailable());
        }
        let source = row
            .fork_source(&checkpoint.source_turn)
            .ok_or_else(unavailable)?;
        let folder = row.row.folder.clone();
        let repository = self
            .git
            .repository_of(parent, &folder)
            .ok_or_else(unavailable)?;
        self.selected_forks
            .prepare(ForkStart {
                child: Uuid::now_v7(),
                origin: Lineage {
                    parent,
                    source_turn: checkpoint.source_turn.clone(),
                },
                source,
                checkpoint,
                folder,
                repository,
            })
            .ok_or_else(unavailable)
    }

    pub(in crate::threads::runner) fn fail_selected_fork(&mut self, child: Uuid) {
        if self.selected_forks.fail(child) {
            let _ = self.written();
        }
    }
}

fn answer(fork: selected_fork::Outcome) -> Outcome {
    Outcome::SelectedFork { fork }
}

fn new_thread(fork: ForkStart) -> NewThread {
    NewThread {
        managed_id: None,
        delegation: None,
        side_chat: None,
        side_chat_capable: true,
        program: Program::Codex,
        provider_address: None,
        folder: fork.folder.clone(),
        mode: Mode::Ask,
        model: Some(fork.source.model.as_str().to_owned()),
        writable_fork: Some(fork),
        effort: None,
        speed: None,
        prompt: String::new(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: None,
    }
}
