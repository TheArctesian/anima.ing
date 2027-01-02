//! A thread that takes the place of one that stopped before its first prompt went (THR-358).

use agent_threads::drive::Prompt;
use uuid::Uuid;

use super::super::super::thread::Thread;
use super::{NewThread, TreeStart};

/// The first prompt of a thread that stopped before it went, with its files.
#[derive(Clone, Debug)]
pub(in crate::threads::runner) struct Again {
    pub thread: Uuid,
    pub prompt: Prompt,
}

impl NewThread {
    /// A thread of the same kind as the stopped `old`, in its folder and with the copy of the
    /// program that the person named, for its prompt.
    pub(in crate::threads::runner) fn again(old: &Thread, again: Again) -> Self {
        let named = old.named_copy.clone();
        let old = &old.row;
        Self {
            managed_id: None,
            side_chat: None,
            side_chat_capable: false,
            tree: TreeStart::default(),
            program: old.program,
            provider_address: None,
            folder: old.folder.clone(),
            mode: old.mode,
            model: old.model.clone(),
            effort: old.effort,
            speed: None,
            prompt: again.prompt.text.clone(),
            program_path: named,
            draft: None,
            attachments: Vec::new(),
            worktree: None,
            profile: old.profile.clone(),
            again: Some(again),
        }
    }
}
