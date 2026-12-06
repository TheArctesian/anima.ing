use std::path::Path;

use agent_threads::control::repositories::Repository;
use agent_threads::git::GitRefusal;
use uuid::Uuid;

use super::super::place::{Worktree, records::Directory};
use super::super::run::folder::FolderId;
use super::{Engine, Target};

impl Engine {
    pub(in crate::threads) fn selected_repository(
        &self,
        target: Target<'_>,
    ) -> Result<Worktree, GitRefusal> {
        self.closed()?;
        let worktree = self.home.worktree(target.thread, target.repository)?;
        let identity = worktree.record().folder_id.ok_or(GitRefusal::NoWorktree)?;
        if FolderId::of(worktree.folder()) != Some(identity) {
            return Err(GitRefusal::NoWorktree);
        }
        Ok(worktree)
    }

    pub(in crate::threads) fn workspace_repositories(
        &self,
        thread: Uuid,
    ) -> Result<Vec<Repository>, GitRefusal> {
        self.worktree_members(thread).map(|members| {
            members
                .into_iter()
                .map(|(name, worktree)| Repository {
                    name,
                    folder: worktree.folder().to_owned(),
                })
                .collect()
        })
    }

    pub(in crate::threads) fn worktree_members(
        &self,
        thread: Uuid,
    ) -> Result<Vec<(String, Worktree)>, GitRefusal> {
        self.closed()?;
        let records = self.home.records();
        let folder = records.join(thread.to_string());
        let entries = Directory::open(records, &folder, false)
            .and_then(|entries| entries.names())
            .map_err(|_| GitRefusal::NoWorktree)?;
        let mut repositories = Vec::new();
        for entry in entries {
            let file = Path::new(&entry);
            let Some(name) = file.to_str().and_then(|entry| entry.strip_suffix(".json")) else {
                continue;
            };
            if let Ok(worktree) = self.selected_repository(Target {
                thread,
                repository: name,
            }) {
                repositories.push((name.to_owned(), worktree));
            }
        }
        repositories.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        Ok(repositories)
    }
}
