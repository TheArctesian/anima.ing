//! Ordered turn checkpoints and exact associations for timeline review.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agent_threads::control::Change;
use agent_threads::drive::{DriveEvent, TurnOutcome};
use agent_threads::git::{GitAction, GitOutcome};
use uuid::Uuid;

use super::{Access, Asker, Runner, Target};
use crate::threads::git::checkpoint::ReviewCompletion;

#[derive(Debug, Default)]
pub(super) struct Capturing {
    ordered: Arc<tokio::sync::Mutex<()>>,
    undisturbed: Option<Arc<AtomicBool>>,
}

impl Runner {
    /// Takes the checkpoint of the turn of `thread` that ended, away from the loop, when the
    /// thread runs in a worktree of the runner. Its number is one more than the last
    /// checkpoint, so a restart of the runner goes on where it was.
    pub(in crate::threads::runner) fn git_turn_ended(&mut self, thread: Uuid) {
        let (Ok(engine), Some(row)) = (&self.git.engine, self.threads.get(&thread)) else {
            return;
        };
        let Some(repository) = self.git.repository_of(thread, &row.row.folder) else {
            return;
        };
        let engine = engine.clone();
        let sequence = row.kept().last().and_then(|update| match &update.change {
            Change::Said {
                event:
                    DriveEvent::TurnEnded {
                        outcome: TurnOutcome::Completed,
                        ..
                    },
            } => Some(update.seq),
            _ => None,
        });
        let pending = self.git.turns.entry(thread).or_default();
        let undisturbed = Arc::new(AtomicBool::new(true));
        let completion = sequence.map(|sequence| ReviewCompletion {
            sequence,
            undisturbed: Arc::clone(&undisturbed),
        });
        pending.undisturbed = Some(undisturbed);
        let one_at_a_time = Arc::clone(&pending.ordered);
        tokio::spawn(async move {
            let _alone = one_at_a_time.lock().await;
            let target = Target {
                thread,
                repository: &repository,
            };
            let person = Asker {
                agent: false,
                running: false,
                thread: None,
                access: Access::Confined,
            };
            let last = match engine.call(person, target, GitAction::Checkpoints).await {
                GitOutcome::Checkpoints { checkpoints } => {
                    checkpoints.iter().map(|checkpoint| checkpoint.turn).max()
                }
                _ => None,
            };
            let turn = last.map_or(1, |last| last.saturating_add(1));
            // The answer of `git` can hold text of the repository: only the fact is logged.
            let taken = if completion.is_none() {
                engine.turn_ended(target, turn).await
            } else {
                engine.turn_checkpoint(target, turn, completion).await
            };
            if taken.is_err() {
                tracing::warn!(%thread, turn, "the checkpoint of a turn was not taken");
            }
        });
    }

    pub(in crate::threads::runner) fn interrupt_review_checkpoint(&mut self, thread: Uuid) {
        if let Some(pending) = self
            .git
            .turns
            .get_mut(&thread)
            .and_then(|work| work.undisturbed.take())
        {
            pending.store(false, Ordering::SeqCst);
        }
    }
}
