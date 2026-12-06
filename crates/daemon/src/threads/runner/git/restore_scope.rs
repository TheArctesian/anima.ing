//! Prevent prompts from racing an explicit file restore in this registered worktree.

use std::sync::Arc;

use agent_threads::control::RunState;
use agent_threads::git::{GitAction, GitRefusal, RestoreFiles};
use uuid::Uuid;

use super::{Gits, Runner};

impl Gits {
    pub(in crate::threads::runner) fn restoring(&self, thread: Uuid) -> bool {
        self.restoring
            .get(&thread)
            .is_some_and(|guard| Arc::strong_count(guard) > 1)
    }

    fn hold_restore(&mut self, thread: Uuid) -> Arc<()> {
        self.restoring
            .retain(|_, guard| Arc::strong_count(guard) > 1);
        Arc::clone(self.restoring.entry(thread).or_default())
    }
}

impl Runner {
    pub(super) fn hold_file_restore(
        &mut self,
        thread: Uuid,
        repository: &str,
        action: &GitAction,
    ) -> Result<Option<Arc<()>>, GitRefusal> {
        let GitAction::RestoreFiles { restore } = action else {
            return Ok(None);
        };
        let stored = self.threads.get(&thread).ok_or(GitRefusal::NoWorktree)?;
        let registered = self.git.repository_of(thread, &stored.row.folder);
        if registered.as_deref() != Some(repository) {
            return Err(GitRefusal::NoWorktree);
        }
        if self.git.restoring(thread)
            || stored.turns_waiting() > 0
            || matches!(
                stored.row.state,
                RunState::Starting | RunState::Working | RunState::NeedsYou
            )
        {
            return Err(GitRefusal::Running);
        }
        Ok((!matches!(restore, RestoreFiles::Preview { .. }))
            .then(|| self.git.hold_restore(thread)))
    }
}
