//! Prevent prompts from racing an explicit file restore in this registered worktree.

use std::sync::Arc;

use agent_threads::control::RunState;
use agent_threads::git::{GitAction, GitRefusal, RestoreFiles};
use uuid::Uuid;

use super::{Gits, Runner};
use crate::threads::git::Target;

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
        if stored.row.lineage.is_some() || stored.row.provider_address.is_some() {
            return Err(GitRefusal::NoWorktree);
        }
        let listed = &stored.row.folder;
        let primary = self
            .git
            .repository_of(thread, listed)
            .ok_or(GitRefusal::NoWorktree)?;
        self.git
            .read_engine()
            .ok_or(GitRefusal::NoWorktree)?
            .restore_authority(Target { thread, repository }, (&primary, listed))?;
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
