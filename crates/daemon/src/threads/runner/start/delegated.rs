//! An operator-requested child runs a fresh brief in its own registered worktree.

use std::path::PathBuf;

use agent_threads::control::delegation::{Reservation, StartState};
use agent_threads::control::{Outcome, Refusal, RunState};
use agent_threads::drive::{Mode, Program};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::super::Runner;
use super::super::socket::Caller;
use super::NewThread;
use super::new_thread::NewWorktree;

const MAX_BRIEF: usize = 16_384;

#[derive(Clone, Copy)]
pub(in crate::threads::runner) struct Identity {
    pub parent: Uuid,
    pub child: Uuid,
}

pub(in crate::threads::runner) struct ChildBrief {
    pub parent: Uuid,
    pub request: Uuid,
    pub brief: String,
}

impl Runner {
    pub(in crate::threads::runner) async fn start_child(
        &mut self,
        child_brief: ChildBrief,
        back: Caller,
    ) -> Result<(), Refusal> {
        let ChildBrief {
            parent,
            request,
            brief,
        } = child_brief;
        let project = self.delegation_project(parent)?;
        self.delegation_slot(parent, request)?;
        let row = &self.threads.get(&parent).ok_or(Refusal::UnknownThread)?.row;
        if brief.trim().is_empty() || brief.len() > MAX_BRIEF {
            return Err(Refusal::BadValue);
        }
        let scope = serde_json::to_vec(&(row.program, row.mode, &row.model, &project, &brief))
            .map_err(|_| Refusal::BadValue)?;
        let fingerprint = Sha256::digest(scope).into();
        let reservation = self
            .delegated_starts
            .reserve(parent, request, fingerprint)
            .map_err(|_| Refusal::BadValue)?;
        let child = match reservation {
            Reservation::Fresh(receipt) => receipt.child,
            Reservation::Existing(receipt) => {
                return self.existing_child(receipt.child, receipt.state, &back);
            }
        };
        let new = NewThread {
            managed_id: None,
            delegation: Some(Identity { parent, child }),
            side_chat: None,
            side_chat_capable: true,
            program: row.program,
            provider_address: None,
            folder: project,
            mode: row.mode,
            model: row.model.clone(),
            effort: None,
            speed: None,
            prompt: brief,
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: Some(NewWorktree { base: None }),
            // The child starts with the default profile of its program (R-784).
            profile: None,
        };
        if !self.written() {
            return Err(unconfirmed(child));
        }
        if let Err(refused) = self.start(new, back).await {
            self.finish_child(child, StartState::Refused);
            return Err(refused);
        }
        Ok(())
    }

    fn delegation_slot(&self, parent: Uuid, request: Uuid) -> Result<(), Refusal> {
        if self.delegated_starts.owner_of(parent).is_some() {
            return Err(Refusal::CannotChange {
                said: "Choose the root thread to start another delegated child.".into(),
            });
        }
        if !self.delegated_starts.contains_request(request)
            && self.delegated_starts.count(parent)
                >= usize::try_from(self.limits.children).unwrap_or(usize::MAX)
        {
            return Err(Refusal::OverLimit {
                limits: self.limits,
            });
        }
        Ok(())
    }

    fn existing_child(
        &mut self,
        child: Uuid,
        state: StartState,
        back: &Caller,
    ) -> Result<(), Refusal> {
        match state {
            StartState::Started => {
                let row = &self.threads.get(&child).ok_or(Refusal::UnknownThread)?.row;
                let folder = row.folder.clone();
                self.answer_call(
                    back,
                    Some(child),
                    Outcome::Started {
                        thread: child,
                        folder,
                    },
                );
                Ok(())
            }
            StartState::Reserved => Err(unconfirmed(child)),
            StartState::Refused => Err(Refusal::CannotChange {
                said: "The runner already refused this delegated start.".into(),
            }),
        }
    }

    fn delegation_project(&self, parent: Uuid) -> Result<PathBuf, Refusal> {
        let row = &self.threads.get(&parent).ok_or(Refusal::UnknownThread)?.row;
        if row.program != Program::Codex
            || row.mode == Mode::Plan
            || row.lineage.is_some()
            || row.provider_address.is_some()
            || matches!(
                row.state,
                RunState::Starting | RunState::Stopped | RunState::Unknown
            )
        {
            return Err(Refusal::CannotChange {
                said: "Choose an active local Codex thread with a registered worktree.".into(),
            });
        }
        self.git
            .registered_project(parent, &row.folder)
            .ok_or(Refusal::FolderNotPermitted)
    }

    pub(in crate::threads::runner) fn verify_child(
        &self,
        child: Uuid,
        new: &NewThread,
    ) -> Result<(), Refusal> {
        let indexed = self.delegated_starts.owner_of(child);
        let Some(identity) = new.delegation else {
            return if indexed.is_none() {
                Ok(())
            } else {
                Err(Refusal::BadValue)
            };
        };
        let parent = identity.parent;
        if indexed != Some(parent) || identity.child != child || new.managed_id.is_some() {
            return Err(Refusal::BadValue);
        }
        let project = self.delegation_project(parent)?;
        let owner = &self.threads.get(&parent).ok_or(Refusal::UnknownThread)?.row;
        if owner.mode != new.mode
            || owner.program != new.program
            || owner.model != new.model
            || self.git.registered_project(child, &new.folder).as_ref() != Some(&project)
        {
            return Err(Refusal::FolderNotPermitted);
        }
        Ok(())
    }

    pub(in crate::threads::runner) fn finish_child(
        &mut self,
        child: Uuid,
        state: StartState,
    ) -> bool {
        if self.delegated_starts.owner_of(child).is_none() {
            return false;
        }
        let previous = self.delegated_starts.clone();
        if !self.delegated_starts.finish(child, state) {
            return false;
        }
        if self.written() {
            return true;
        }
        self.delegated_starts = previous;
        false
    }
}

pub(in crate::threads::runner) fn unconfirmed(child: Uuid) -> Refusal {
    Refusal::CannotChange {
        said: format!(
            "The delegated start of {child} is unconfirmed. This request will not start a second child."
        ),
    }
}
