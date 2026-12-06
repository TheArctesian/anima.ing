//! File-only restore of an explicitly reviewed checkpoint (TH44).

use std::path::Path;

use agent_threads::git::{GitOutcome, GitRefusal, RestoreFiles};

use super::changes::{self, Look};
use super::checkpoint;
use super::place::{Worktree, own};
use super::revert;
use super::run::{Git, GitError, Run, folder::FolderId};
use super::workspace::limit_preview;
use super::{Engine, Target};

mod receipt;
use receipt::Receipt;

impl Engine {
    pub(in crate::threads) fn restore_authority(
        &self,
        target: Target<'_>,
        (primary, listed): (&str, &Path),
    ) -> Result<(), GitRefusal> {
        let anchor = self.home.worktree(target.thread, primary)?;
        if anchor.folder() != listed {
            return Err(GitRefusal::NoWorktree);
        }
        if target.repository != primary {
            let selected = self.home.worktree(target.thread, target.repository)?;
            for worktree in [&anchor, &selected] {
                let expected = worktree.record().folder_id.ok_or(GitRefusal::NoWorktree)?;
                if FolderId::of(worktree.folder()) != Some(expected) {
                    return Err(GitRefusal::NoWorktree);
                }
            }
        }
        Ok(())
    }
}

pub(super) async fn run(
    git: &Git,
    worktree: &Worktree,
    request: RestoreFiles,
) -> Result<GitOutcome, GitRefusal> {
    match request {
        RestoreFiles::Preview { turn } => preview(git, worktree, turn).await,
        RestoreFiles::Apply {
            turn,
            preview,
            checkpoint,
        } => apply(git, worktree, turn, (&preview, &checkpoint)).await,
        RestoreFiles::Undo { receipt } => undo(git, worktree, &receipt).await,
    }
}

async fn turn_ref(git: &Git, worktree: &Worktree, turn: u32) -> Result<String, GitRefusal> {
    let name = checkpoint::turn_ref(worktree.thread(), turn);
    resolve(git, worktree, &name)
        .await
        .map_err(|_| GitRefusal::UnknownCheckpoint)
}

async fn preview(git: &Git, worktree: &Worktree, turn: u32) -> Result<GitOutcome, GitRefusal> {
    let target = turn_ref(git, worktree, turn).await?;
    let current = checkpoint::snapshot(git, worktree).await?;
    let patches = Look::Patches {
        ignore_whitespace: false,
    };
    let mut changes = changes::between(git, worktree, (&current, &target), patches).await?;
    limit_preview(&mut changes);
    let complete = !changes.truncated
        && !changes.files.is_empty()
        && changes
            .files
            .iter()
            .all(|file| !file.binary && file.patch.is_some());
    let preview = if complete {
        Some(Receipt::Preview.keep(git, worktree, &current).await?)
    } else {
        Receipt::Preview.clear(git, worktree).await?;
        None
    };
    Ok(GitOutcome::RestorePreview {
        turn,
        checkpoint: target,
        preview,
        changes,
    })
}

async fn apply(
    git: &Git,
    worktree: &Worktree,
    turn: u32,
    (preview, checkpoint): (&str, &str),
) -> Result<GitOutcome, GitRefusal> {
    let target = turn_ref(git, worktree, turn).await?;
    let approved = Receipt::Preview.reviewed(git, worktree, preview).await?;
    if target != checkpoint {
        return Err(GitRefusal::NotReviewed);
    }
    let (head, tree) = checked_tree(git, worktree, (&approved, &approved)).await?;
    let receipt = keep_undo(git, worktree, (&head, &tree, &target)).await?;
    Receipt::Preview.clear(git, worktree).await?;
    restore(git, worktree, (&approved, &target)).await?;
    Ok(GitOutcome::FilesRestored { receipt })
}

async fn undo(git: &Git, worktree: &Worktree, receipt: &str) -> Result<GitOutcome, GitRefusal> {
    let approved = Receipt::Undo.reviewed(git, worktree, receipt).await?;
    let previous_target = resolve(git, worktree, &format!("{approved}^2")).await?;
    checked_tree(git, worktree, (&approved, &previous_target)).await?;
    restore(git, worktree, (&previous_target, &approved)).await?;
    Ok(GitOutcome::RestoreUndone)
}

async fn checked_tree(
    git: &Git,
    worktree: &Worktree,
    (before, expected): (&str, &str),
) -> Result<(String, String), GitRefusal> {
    let head = resolve(git, worktree, &format!("{before}^1")).await?;
    if own::tip(git, worktree).await?.commit.as_deref() != Some(head.as_str()) {
        return Err(GitRefusal::NotReviewed);
    }
    let tree = checkpoint::tree_now(git, worktree, Some(&head)).await?;
    let expected = resolve(git, worktree, &format!("{expected}^{{tree}}")).await?;
    if tree != expected {
        return Err(GitRefusal::NotReviewed);
    }
    Ok((head, tree))
}

async fn keep_undo(
    git: &Git,
    worktree: &Worktree,
    (head, tree, target): (&str, &str, &str),
) -> Result<String, GitError> {
    let mut run = Run::new(
        worktree.folder(),
        [
            "commit-tree",
            tree,
            "-p",
            head,
            "-p",
            target,
            "-m",
            "anima file restore undo",
        ],
    );
    for (name, value) in checkpoint::WHO {
        run = run.with_env(name, value);
    }
    let undo = git.text(run).await?;
    Receipt::Undo.keep(git, worktree, &undo).await
}

async fn restore(
    git: &Git,
    worktree: &Worktree,
    (from, to): (&str, &str),
) -> Result<(), GitRefusal> {
    if let Err(why) = revert::files_as_at(git, worktree, (from, to)).await {
        if revert::files_as_at(git, worktree, (to, from))
            .await
            .is_err()
        {
            tracing::warn!(thread = %worktree.thread(), "file restore rollback did not finish");
        }
        return Err(why.into());
    }
    Ok(())
}

// Only private runner refs and IDs already resolved from those refs reach Git.
async fn resolve(git: &Git, worktree: &Worktree, reference: &str) -> Result<String, GitError> {
    git.text(Run::new(
        worktree.folder(),
        ["rev-parse", "--verify", "--end-of-options", reference],
    ))
    .await
}
