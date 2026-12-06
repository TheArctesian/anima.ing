//! Preview and undo evidence stays with the registered worktree that issued it.

use agent_threads::git::GitRefusal;
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::{Git, GitError, Run, Worktree, checkpoint, resolve};

pub(super) enum Receipt {
    Preview,
    Undo,
}

impl Receipt {
    fn refs(&self, thread: Uuid) -> (String, String) {
        let legacy = match self {
            Self::Preview => checkpoint::restore_preview_ref(thread),
            Self::Undo => checkpoint::restore_undo_ref(thread),
        };
        let scoped = format!("{legacy}-scoped");
        (legacy, scoped)
    }

    pub(super) async fn reviewed(
        &self,
        git: &Git,
        worktree: &Worktree,
        proof: &str,
    ) -> Result<String, GitRefusal> {
        let (legacy, scoped) = self.refs(worktree.thread());
        if let Ok(revision) = resolve(git, worktree, &scoped).await {
            return (Self::proof(worktree, &scoped, &revision)? == proof)
                .then_some(revision)
                .ok_or(GitRefusal::NotReviewed);
        }
        // Pending approvals issued by an older runner use the private legacy ref.
        let revision = resolve(git, worktree, &legacy)
            .await
            .map_err(|_| GitRefusal::NotReviewed)?;
        (revision == proof)
            .then_some(revision)
            .ok_or(GitRefusal::NotReviewed)
    }

    pub(super) async fn keep(
        &self,
        git: &Git,
        worktree: &Worktree,
        revision: &str,
    ) -> Result<String, GitError> {
        let (legacy, scoped) = self.refs(worktree.thread());
        let proof = Self::proof(worktree, &scoped, revision)?;
        let commands = format!("update {scoped} {revision}\ndelete {legacy}\n");
        update(git, worktree, &commands).await?;
        Ok(proof)
    }

    pub(super) async fn clear(&self, git: &Git, worktree: &Worktree) -> Result<(), GitError> {
        let (legacy, scoped) = self.refs(worktree.thread());
        let commands = format!("delete {legacy}\ndelete {scoped}\n");
        update(git, worktree, &commands).await
    }

    fn proof(worktree: &Worktree, scoped: &str, revision: &str) -> Result<String, GitError> {
        let record = worktree.record();
        let identity = serde_json::to_vec(&record.folder_id)
            .map_err(|error| GitError::Files(std::io::Error::other(error)))?;
        let mut hash = Sha256::new();
        hash.update(b"anima-file-restore-scoped\0");
        for field in [
            record.own.as_os_str().as_encoded_bytes(),
            &identity,
            scoped.as_bytes(),
            revision.as_bytes(),
        ] {
            hash.update(field);
            hash.update([0]);
        }
        Ok(crate::model::fetch::hex(&hash.finalize()))
    }
}

async fn update(git: &Git, worktree: &Worktree, commands: &str) -> Result<(), GitError> {
    let commands = format!("start\n{commands}prepare\ncommit\n");
    let run = Run::new(worktree.folder(), ["update-ref", "--no-deref", "--stdin"])
        .with_input(commands.into_bytes());
    git.output(run).await.map(drop)
}
