//! Short-lived push approvals tied to the worktree, exact ref, destination and trusted settings.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use agent_threads::git::{GitOutcome, GitRefusal};
use uuid::Uuid;

use super::{Ready, Worktree};

const MAX_REVIEWS: usize = 32;
const REVIEW_TTL: Duration = Duration::from_secs(300);

#[derive(Debug, Default)]
pub(in crate::threads::git) struct Reviews(VecDeque<Review>);

struct Review {
    id: Uuid,
    expires: Instant,
    thread: Uuid,
    folder: std::path::PathBuf,
    identity: Option<super::super::run::folder::FolderId>,
    settings: String,
    ready: Ready,
}

// Ready holds an address that may include a credential.
impl std::fmt::Debug for Review {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Review")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl Reviews {
    pub(in crate::threads::git) fn prepare(
        &mut self,
        worktree: &Worktree,
        settings: String,
        ready: Ready,
    ) -> GitOutcome {
        let id = Uuid::now_v7();
        let outcome = GitOutcome::PushPreview {
            review: id,
            remote: ready.remote.clone(),
            url: ready.shown.clone(),
            branch: ready.branch.clone(),
            commit: ready.commit.clone(),
        };
        self.0.push_front(Review {
            id,
            expires: Instant::now() + REVIEW_TTL,
            thread: worktree.thread(),
            folder: worktree.folder().to_owned(),
            identity: worktree.record().folder_id,
            settings,
            ready,
        });
        self.0.truncate(MAX_REVIEWS);
        outcome
    }

    pub(in crate::threads::git) fn consume(
        &mut self,
        id: Uuid,
        worktree: &Worktree,
        settings: &str,
        ready: &Ready,
    ) -> Result<(), GitRefusal> {
        let at = self.0.iter().position(|review| {
            review.id == id
                && review.thread == worktree.thread()
                && review.folder == worktree.folder()
        });
        let review = at
            .and_then(|at| self.0.remove(at))
            .ok_or(GitRefusal::PushReviewChanged)?;
        if review.expires <= Instant::now()
            || review.identity != worktree.record().folder_id
            || review.settings != settings
            || &review.ready != ready
        {
            return Err(GitRefusal::PushReviewChanged);
        }
        Ok(())
    }
}
