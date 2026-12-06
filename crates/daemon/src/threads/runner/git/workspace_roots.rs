//! Additional worktree roots the local runner handed to a thread.

use std::path::{Path, PathBuf};

use agent_threads::control::ThreadRow;
use agent_threads::drive::Program;
use serde::{Deserialize, Serialize};

use super::Gits;
use crate::threads::git::place::records::Directory;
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
        let configured = self.home.as_ref()?;
        let primary = self.repository_of(row.id, &row.folder)?;
        let own = configured.worktree(row.id, &primary).ok()?;
        if own.folder() != row.folder
            || FolderId::of(own.folder()) != own.record().folder_id
            || own.record().folder_id.is_none()
        {
            return None;
        }
        let records = configured.records();
        let folder = records.join(row.id.to_string());
        let entries = Directory::open(records, &folder, false)
            .ok()?
            .names()
            .ok()?;
        let roots = entries
            .into_iter()
            .filter_map(|entry| {
                let name = entry.to_str()?.strip_suffix(".json")?;
                if name == primary {
                    return None;
                }
                let worktree = configured.worktree(row.id, name).ok()?;
                let root = WorkspaceRoot {
                    folder: worktree.folder().to_owned(),
                    identity: worktree.record().folder_id?,
                };
                root.current()?;
                Some(root)
            })
            .collect();
        Some(roots)
    }
}
