//! A registered worktree's read-only Changes panel.

use agent_threads::git::workspace::{Outcome, Refusal};
use agent_threads::git::{GitRefusal, Scope};

use super::{Engine, Target, changes, checkpoint};

const MOST_TURNS: usize = 100;
const MOST_FILES: usize = 400;
const MOST_PATCH_BYTES: usize = 256 * 1024;

impl Engine {
    pub(in crate::threads) async fn workspace_changes(
        &self,
        target: Target<'_>,
        scope: Scope,
    ) -> Outcome {
        self.preview(target, scope)
            .await
            .unwrap_or_else(|refused| Outcome::Refused {
                why: match refused {
                    GitRefusal::NoWorktree | GitRefusal::BadPath => Refusal::NoWorktree,
                    GitRefusal::UnknownCheckpoint => Refusal::UnknownCheckpoint,
                    GitRefusal::RecordsHeld => Refusal::RecordsHeld,
                    GitRefusal::Expired => Refusal::Expired,
                    _ => Refusal::Unavailable,
                },
            })
    }

    async fn preview(&self, target: Target<'_>, scope: Scope) -> Result<Outcome, GitRefusal> {
        self.closed()?;
        let _index = self.index(target).await;
        self.closed()?;
        let worktree = self.home.worktree(target.thread, target.repository)?;
        let git = self.git.for_worktree(&worktree).await?;
        let checkpoints = checkpoint::list(&git, &worktree).await?;
        let turns = checkpoints
            .iter()
            .skip(checkpoints.len().saturating_sub(MOST_TURNS))
            .map(|checkpoint| checkpoint.turn)
            .filter(|turn| *turn > 0)
            .collect();
        let mut changes = changes::shown(&git, &worktree, (scope, false), false).await?;
        if changes.files.len() > MOST_FILES {
            changes.truncated = true;
            changes.files.truncate(MOST_FILES);
        }
        let mut remaining = MOST_PATCH_BYTES;
        for file in &mut changes.files {
            let bytes = file.patch.as_ref().map_or(0, String::len);
            if let Some(left) = remaining.checked_sub(bytes) {
                remaining = left;
            } else {
                changes.truncated = true;
                file.patch = None;
            }
        }
        Ok(Outcome::Ready { turns, changes })
    }
}
