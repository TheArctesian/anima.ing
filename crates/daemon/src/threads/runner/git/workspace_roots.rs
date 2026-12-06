//! Additional worktree roots the local runner handed to a thread.

use std::path::{Path, PathBuf};

use agent_threads::control::ThreadRow;
use agent_threads::drive::Program;
use serde::{Deserialize, Serialize};

use super::Gits;
use crate::threads::git::run::folder::FolderId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct WorkspaceRoot {
    folder: PathBuf,
    identity: FolderId,
}

impl WorkspaceRoot {
    pub(in crate::threads::runner) fn current(&self) -> Option<&Path> {
        (FolderId::of(&self.folder) == Some(self.identity)).then_some(self.folder.as_path())
    }
}

impl Gits {
    pub(in crate::threads::runner) fn workspace_roots(
        &self,
        row: &ThreadRow,
    ) -> Vec<WorkspaceRoot> {
        if row.program != Program::Codex || row.lineage.is_some() || row.provider_address.is_some()
        {
            return Vec::new();
        }
        self.read_workspace_roots(row).unwrap_or_default()
    }

    fn read_workspace_roots(&self, row: &ThreadRow) -> Option<Vec<WorkspaceRoot>> {
        let engine = self.read_engine()?;
        let primary = self.repository_of(row.id, &row.folder)?;
        let worktrees = engine.worktree_members(row.id).ok()?;
        if !worktrees
            .iter()
            .any(|(name, worktree)| *name == primary && worktree.folder() == row.folder)
        {
            return None;
        }
        Some(
            worktrees
                .into_iter()
                .filter_map(|(name, worktree)| {
                    (name != primary).then_some(WorkspaceRoot {
                        folder: worktree.folder().to_owned(),
                        identity: worktree.record().folder_id?,
                    })
                })
                .collect(),
        )
    }
}
