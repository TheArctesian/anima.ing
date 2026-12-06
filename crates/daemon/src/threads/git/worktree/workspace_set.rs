//! Make the registered worktrees of one thread under one pending lease.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use agent_threads::git::GitRefusal;
use uuid::Uuid;

use super::{Made, Pending, Plan, Shown, Undo, undoable};
use crate::threads::git::{Engine, place};

impl Engine {
    /// The first plan is the primary working directory. Every newly made sibling shares its
    /// pending lease; a later refusal takes back the new worktrees and leaves reused ones intact.
    pub(in crate::threads) async fn worktree_set_pending(
        &self,
        plans: &[Plan<'_>],
        shown: Shown<'_>,
    ) -> Result<Pending, GitRefusal> {
        let primary = plans.first().ok_or(GitRefusal::BadPath)?;
        let thread = primary.thread;
        self.closed()?;
        let prepared = checked(plans, thread)?;
        let mut members = plans.iter().zip(&prepared);
        let (plan, (folder, name)) = members.next().ok_or(GitRefusal::BadPath)?;
        let thread_lock = self.alone(thread, "").await;
        let primary_lock = self.alone(thread, name).await;
        let (made, undo) = self.pending_member(plan, folder, shown).await?;
        let mut pending = Pending::new(made, undo, [thread_lock, primary_lock]);
        for (plan, (folder, name)) in members {
            let lock = self.alone(thread, name).await;
            let (_, undo) = self.pending_member(plan, folder, shown).await?;
            pending.joined(undo, lock);
        }
        Ok(pending)
    }

    async fn pending_member(
        &self,
        plan: &Plan<'_>,
        folder: &Path,
        shown: Shown<'_>,
    ) -> Result<(Made, Option<Undo>), GitRefusal> {
        // One first copy from a project at a time, including from different threads.
        let _copy = self.alone(Uuid::nil(), &folder.to_string_lossy()).await;
        self.closed()?;
        undoable(
            &self.git,
            &self.home,
            Plan {
                project: folder,
                ..*plan
            },
            shown,
        )
        .await
    }
}

fn checked(plans: &[Plan<'_>], thread: Uuid) -> Result<Vec<(PathBuf, String)>, GitRefusal> {
    let mut seen = BTreeSet::new();
    plans
        .iter()
        .map(|plan| {
            if plan.thread != thread || !plan.project.is_absolute() {
                return Err(GitRefusal::BadPath);
            }
            let folder =
                std::fs::canonicalize(plan.project).map_err(|_| GitRefusal::NotARepository)?;
            let name =
                place::folder_name(&folder.file_name().unwrap_or_default().to_string_lossy());
            if !seen.insert(name.to_ascii_lowercase()) {
                return Err(GitRefusal::BadPath);
            }
            Ok((folder, name))
        })
        .collect()
}
