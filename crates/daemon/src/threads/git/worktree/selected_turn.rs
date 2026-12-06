//! Seeds a new worktree from a registered thread's exact private checkpoint.

use std::path::Path;

use agent_threads::git::GitRefusal;
use uuid::Uuid;

use super::{Pending, Plan, undoable_from};
use crate::threads::git::{
    Engine, Target, Worktree, checkpoint, place, revert,
    run::{Git, GitError, Run},
};

pub(in crate::threads) struct ForkCheckpoint<'a> {
    pub source: Target<'a>,
    pub folder: &'a Path,
    pub turn_end: u64,
    pub commit: &'a str,
}

impl Engine {
    pub(in crate::threads) async fn fork_worktree_pending(
        &self,
        reviewed: ForkCheckpoint<'_>,
        child: Uuid,
    ) -> Result<Pending, GitRefusal> {
        if child.is_nil() || child == reviewed.source.thread || reviewed.turn_end == 0 {
            return Err(GitRefusal::UnknownCheckpoint);
        }
        let _source = self
            .alone(reviewed.source.thread, reviewed.source.repository)
            .await;
        let _source_index = self.index(reviewed.source).await;
        self.closed()?;
        let source = self
            .home
            .worktree(reviewed.source.thread, reviewed.source.repository)?;
        if source.folder() != reviewed.folder {
            return Err(GitRefusal::NoWorktree);
        }
        let from = self.git.for_worktree(&source).await?;
        verify_checkpoint(&from, &source, &reviewed).await?;
        let base = resolve(&from, source.folder(), reviewed.commit, "^1").await?;
        let expected = resolve(&from, source.folder(), reviewed.commit, "^{tree}").await?;
        let project = &source.record().project;
        let name = place::folder_name(&project.file_name().unwrap_or_default().to_string_lossy());
        let child_lock = self.alone(child, "").await;
        let tree_lock = self.alone(child, &name).await;
        let copy = self.alone(Uuid::nil(), &project.to_string_lossy()).await;
        self.closed()?;
        let plan = Plan {
            thread: child,
            project,
            base: None,
        };
        let (made, undo) = undoable_from((&self.git, &self.home), plan, None, Some(&base)).await?;
        let pending = Pending::new(made, undo, [child_lock, tree_lock]);
        drop(copy);
        let destination = &pending.made().worktree;
        if destination.record().project != *project
            || destination.record().common_dir != source.record().common_dir
        {
            return Err(GitRefusal::NoWorktree);
        }
        revert::project_tree(
            &from,
            &source,
            destination.folder(),
            (&base, reviewed.commit),
        )
        .await?;
        let git = self.git.for_worktree(destination).await?;
        let verified = checkpoint::tree_now(&git, destination, Some(&base)).await?;
        if verified != expected {
            return Err(GitRefusal::UnknownCheckpoint);
        }
        checkpoint::capture(&git, destination, 0, None).await?;
        Ok(pending)
    }
}

async fn verify_checkpoint(
    git: &Git,
    source: &Worktree,
    reviewed: &ForkCheckpoint<'_>,
) -> Result<(), GitRefusal> {
    let listed = checkpoint::list(git, source).await?;
    let mut selected = listed
        .iter()
        .filter(|entry| entry.turn_end == Some(reviewed.turn_end));
    if selected
        .next()
        .is_none_or(|entry| entry.commit != reviewed.commit)
        || selected.next().is_some()
    {
        return Err(GitRefusal::UnknownCheckpoint);
    }
    Ok(())
}

async fn resolve(git: &Git, folder: &Path, commit: &str, suffix: &str) -> Result<String, GitError> {
    let reference = format!("{commit}{suffix}");
    git.text(Run::new(folder, ["rev-parse", "--verify", &reference]))
        .await
}
