//! A registered worktree's read-only Changes panel.

use agent_threads::git::workspace::{Outcome, Refusal};
use agent_threads::git::{Changes, GitRefusal, Scope};

use super::{Engine, Target, changes, checkpoint};

mod repositories;

const MOST_TURNS: usize = 100;
const MOST_FILES: usize = 400;
const MOST_PATCH_BYTES: usize = 256 * 1024;
const MOST_PATCH_LINES: usize = 1_500;

impl Engine {
    pub(in crate::threads) fn workspace_reviewable(&self, target: Target<'_>) -> bool {
        self.closed().is_ok() && self.registered(target)
    }

    pub(in crate::threads) async fn workspace_changes(
        &self,
        target: Target<'_>,
        request: (Scope, Option<u64>),
    ) -> Outcome {
        self.preview(target, request)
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

    async fn preview(
        &self,
        target: Target<'_>,
        (scope, turn_end): (Scope, Option<u64>),
    ) -> Result<Outcome, GitRefusal> {
        self.closed()?;
        let _index = self.index(target).await;
        self.closed()?;
        let worktree = self.home.worktree(target.thread, target.repository)?;
        let git = self.git.for_worktree(&worktree).await?;
        let checkpoints = checkpoint::list(&git, &worktree).await?;
        let scope = match turn_end {
            Some(seq) if scope == Scope::Thread && seq > 0 => {
                let mut matched = checkpoints
                    .iter()
                    .filter(|checkpoint| checkpoint.turn_end == Some(seq));
                let selected = matched.next().ok_or(GitRefusal::UnknownCheckpoint)?;
                if matched.next().is_some() {
                    return Err(GitRefusal::UnknownCheckpoint);
                }
                Scope::Turn {
                    turn: selected.turn,
                }
            }
            Some(_) => return Err(GitRefusal::UnknownCheckpoint),
            None => scope,
        };
        let checkpoint = match scope {
            Scope::Turn { turn } => checkpoints
                .iter()
                .find(|checkpoint| checkpoint.turn == turn)
                .cloned(),
            _ => None,
        };
        let turns = checkpoints
            .iter()
            .skip(checkpoints.len().saturating_sub(MOST_TURNS))
            .map(|checkpoint| checkpoint.turn)
            .filter(|turn| *turn > 0)
            .collect();
        let mut changes = changes::shown(&git, &worktree, (scope, false), false).await?;
        limit_preview(&mut changes);
        Ok(Outcome::Ready {
            turns,
            changes,
            checkpoint,
            viewed: Vec::new(),
            comments: Vec::new(),
            commentable: false,
        })
    }
}

pub(super) fn limit_preview(changes: &mut Changes) {
    if changes.files.len() > MOST_FILES {
        changes.truncated = true;
        changes.files.truncate(MOST_FILES);
    }
    let mut remaining = MOST_PATCH_BYTES;
    for file in &mut changes.files {
        let Some(patch) = &file.patch else { continue };
        if patch.len() > remaining || patch.lines().nth(MOST_PATCH_LINES).is_some() {
            changes.truncated = true;
            file.patch = None;
        } else {
            remaining -= patch.len();
        }
    }
}

pub(super) async fn review_commit(
    git: &super::run::Git,
    worktree: &super::place::Worktree,
) -> Result<Changes, GitRefusal> {
    let mut changes = changes::of(
        git,
        worktree,
        Scope::Uncommitted,
        changes::Look::Patches {
            ignore_whitespace: false,
        },
    )
    .await?;
    limit_preview(&mut changes);
    if changes.truncated
        || changes.files.is_empty()
        || changes
            .files
            .iter()
            .any(|file| file.binary || file.patch.is_none())
    {
        changes.snapshot = None;
    }
    if let Some(snapshot) = &changes.snapshot {
        checkpoint::keep_reviewed(git, worktree, snapshot).await?;
    }
    Ok(changes)
}
