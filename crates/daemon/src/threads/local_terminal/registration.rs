//! A named terminal revalidates its original worktree away from the runner loop.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;
use uuid::Uuid;

use super::{FolderId, MOST_TERMINALS};
use crate::threads::git::place::Home;

const RECHECK: Duration = Duration::from_secs(2);
static PROBES: Semaphore = Semaphore::const_new(MOST_TERMINALS);

pub(in crate::threads) struct Registration {
    pub home: Home,
    pub thread: Uuid,
    pub repository: String,
    pub folder: (PathBuf, FolderId),
}

impl Registration {
    pub(super) async fn until_revoked(self) {
        let registered = Arc::new(self);
        loop {
            tokio::time::sleep(RECHECK).await;
            let Ok(permit) = PROBES.try_acquire() else {
                return;
            };
            let proof = Arc::clone(&registered);
            let probe = tokio::task::spawn_blocking(move || {
                // A blocked mount retains its permit until the syscall returns.
                let _permit = permit;
                proof.matches()
            });
            if !matches!(tokio::time::timeout(RECHECK, probe).await, Ok(Ok(true))) {
                return;
            }
        }
    }

    fn matches(&self) -> bool {
        let (root, identity) = &self.folder;
        self.home
            .recorded(self.thread, &self.repository)
            .is_ok_and(|record| record.folder == *root && record.folder_id == Some(*identity))
            && FolderId::of(root) == Some(*identity)
    }
}
