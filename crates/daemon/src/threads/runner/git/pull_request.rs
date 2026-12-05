use agent_threads::control::Outcome;
use agent_threads::git::{GitAction, GitOutcome, GitRefusal};
use uuid::Uuid;

use super::{Caller, Runner};

impl Runner {
    pub(in crate::threads::runner) fn workspace_pull_request(
        &mut self,
        thread: Uuid,
        agent: bool,
        back: Caller,
    ) {
        let repository = self.threads.get(&thread).and_then(|stored| {
            let row = &stored.row;
            if row.lineage.is_some() || row.provider_address.is_some() {
                return None;
            }
            self.git.repository_of(thread, &row.folder)
        });
        if let Some(repository) = repository {
            self.git_call((thread, repository, GitAction::PullRequest), agent, back);
        } else {
            back.answer(Outcome::Git {
                result: GitOutcome::Refused {
                    why: GitRefusal::NoWorktree,
                },
            });
        }
    }
}
