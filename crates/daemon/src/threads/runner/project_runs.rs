//! A launch ticket is only issued in this runner process and is consumed before the PTY starts.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use agent_threads::control::terminal::scripts::ScriptRunStatus;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::threads::git::run::folder::FolderId;

const MOST_PENDING: usize = 32;
const MOST_RECEIPTS: usize = 128;
const PERMIT_TIME: Duration = Duration::from_mins(5);

#[derive(Debug, PartialEq, Eq)]
pub(super) struct ScriptLaunchScope {
    pub thread: Uuid,
    pub worktree: PathBuf,
    pub identity: FolderId,
    pub id: Uuid,
    pub revision: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct ScriptReceipt {
    session: Uuid,
    thread: Uuid,
    worktree: PathBuf,
    id: Uuid,
    revision: Uuid,
    #[serde(default)]
    status: ScriptRunStatus,
}

#[derive(Debug, Default)]
pub(super) struct ProjectRuns {
    pending: BTreeMap<Uuid, (Instant, ScriptLaunchScope)>,
    receipts: VecDeque<ScriptReceipt>,
}

pub(super) enum Consume {
    Fresh,
    Submitted,
    Expired,
}

impl ProjectRuns {
    pub fn with_receipts(mut receipts: VecDeque<ScriptReceipt>) -> Self {
        receipts.truncate(MOST_RECEIPTS);
        Self {
            pending: BTreeMap::new(),
            receipts,
        }
    }

    pub fn receipts(&self) -> VecDeque<ScriptReceipt> {
        self.receipts.clone()
    }

    pub fn prepare(&mut self, scope: ScriptLaunchScope) -> Option<Uuid> {
        let now = Instant::now();
        self.pending.retain(|_, (expires, _)| *expires > now);
        if self.pending.len() >= MOST_PENDING {
            return None;
        }
        let session = Uuid::now_v7();
        self.pending.insert(session, (now + PERMIT_TIME, scope));
        Some(session)
    }

    pub fn consume(&mut self, session: Uuid, scope: ScriptLaunchScope) -> Consume {
        if self
            .receipts
            .iter()
            .any(|receipt| receipt.session == session && receipt.matches(&scope))
        {
            return Consume::Submitted;
        }
        let eligible = self
            .pending
            .get(&session)
            .is_some_and(|(expires, bound)| *expires > Instant::now() && *bound == scope);
        if !eligible {
            return Consume::Expired;
        }
        self.pending.remove(&session);
        self.receipts.push_front(ScriptReceipt {
            session,
            thread: scope.thread,
            worktree: scope.worktree,
            id: scope.id,
            revision: scope.revision,
            status: ScriptRunStatus::Submitted,
        });
        self.receipts.truncate(MOST_RECEIPTS);
        Consume::Fresh
    }

    pub fn status(
        &self,
        thread: Uuid,
        worktree: &std::path::Path,
        session: Uuid,
    ) -> Option<ScriptRunStatus> {
        let receipt = self.receipts.iter().find(|receipt| {
            receipt.thread == thread && receipt.worktree == worktree && receipt.session == session
        })?;
        Some(receipt.status)
    }

    pub fn finish(&mut self, thread: Uuid, session: Uuid, status: ScriptRunStatus) -> bool {
        if status == ScriptRunStatus::Submitted {
            return false;
        }
        let Some(receipt) = self.receipts.iter_mut().find(|receipt| {
            receipt.thread == thread
                && receipt.session == session
                && receipt.status == ScriptRunStatus::Submitted
        }) else {
            return false;
        };
        receipt.status = status;
        true
    }

    pub fn unconfirm(&mut self, thread: Uuid, session: Uuid) {
        if let Some(receipt) = self
            .receipts
            .iter_mut()
            .find(|receipt| receipt.thread == thread && receipt.session == session)
        {
            receipt.status = ScriptRunStatus::Unconfirmed;
        }
    }
}

impl ScriptReceipt {
    fn matches(&self, scope: &ScriptLaunchScope) -> bool {
        self.thread == scope.thread
            && self.worktree == scope.worktree
            && self.id == scope.id
            && self.revision == scope.revision
    }
}
