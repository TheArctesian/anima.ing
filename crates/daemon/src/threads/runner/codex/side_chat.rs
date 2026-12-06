//! A separate Codex session whose fork must be validated before it accepts a turn.

use std::path::Path;

use agent_threads::drive::{CodexInput, CodexTurn, Model};
use serde_json::Value;

use super::{Call, Codex};

#[derive(Clone, Debug)]
pub(in crate::threads::runner) struct ForkSource {
    pub session: String,
    pub turn: String,
    pub model: Model,
    pub provider: String,
}

#[derive(Debug)]
pub(super) struct Fork {
    source: ForkSource,
    child: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ForkKind {
    SideChat,
    Writable,
}

impl Codex {
    pub(in crate::threads::runner) fn for_side_chat(mut self, source: ForkSource) -> Self {
        self.fork_kind = Some(ForkKind::SideChat);
        self.fork = Some(Fork {
            source,
            child: None,
        });
        self
    }

    pub(in crate::threads::runner) fn for_writable_fork(mut self, source: ForkSource) -> Self {
        self.fork_kind = Some(ForkKind::Writable);
        self.fork = Some(Fork {
            source,
            child: None,
        });
        self
    }

    pub(in crate::threads::runner) fn recover_writable_fork(&mut self) {
        self.fork_kind = Some(ForkKind::Writable);
    }

    pub(in crate::threads::runner) fn side_chat_model(&self) -> Option<Model> {
        self.changed.model.clone().or_else(|| self.model.clone())
    }

    pub(in crate::threads::runner) fn reject_side_chat(&mut self) {
        self.thread = None;
        self.fork = None;
    }

    pub(in crate::threads::runner) fn recover_side_chat(&mut self) {
        self.fork_kind = Some(ForkKind::SideChat);
    }

    pub(in crate::threads::runner) fn waiting_for_side_chat(&self) -> bool {
        self.fork_kind.is_some() && self.thread.is_none()
    }

    pub(super) fn read_side_chat_config(&mut self) -> String {
        let id = self.call(Call::SideChatConfig);
        CodexInput::side_chat_config(id, &self.folder)
    }

    pub(super) fn writable_fork(&self) -> bool {
        self.fork_kind == Some(ForkKind::Writable)
    }

    pub(super) fn configured_to_fork(&mut self, result: &Value) -> Result<Vec<String>, String> {
        let (accepted, reason) = if self.writable_fork() {
            (
                result["writableForkLocal"] == true,
                "The writable fork needs local Codex history and a profile with no configured MCP servers or prompt export.",
            )
        } else {
            (
                result["sideChatToolsInactive"] == true,
                "A read-only side chat needs a folder and account with no enabled MCP servers.",
            )
        };
        if accepted {
            Ok(vec![self.ask_to_fork()?])
        } else {
            Err(reason.to_owned())
        }
    }

    pub(super) fn ask_to_fork(&mut self) -> Result<String, String> {
        let id = self.call(Call::SideChatFork);
        let source = &self
            .fork
            .as_ref()
            .ok_or_else(|| unverified(self.writable_fork()))?
            .source;
        let boundary = CodexTurn {
            thread: &source.session,
            turn: &source.turn,
        };
        if self.writable_fork() {
            return Ok(CodexInput::selected_fork(
                id,
                boundary,
                &self.folder,
                (&source.model, &source.provider),
            ));
        }
        Ok(CodexInput::side_chat(
            id,
            boundary,
            &self.folder,
            &source.model,
        ))
    }

    pub(super) fn check_fork(&mut self, result: &Value) -> Result<Vec<String>, String> {
        let writable = self.writable_fork();
        let fork = self.fork.as_mut().ok_or_else(|| unverified(writable))?;
        let thread = &result["thread"];
        let child = thread["id"]
            .as_str()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| unverified(writable))?;
        if !fork.matches(result, child, &self.folder)
            || !matches_policy(result, &self.folder, writable)
        {
            return Err(unverified(writable));
        }
        if writable {
            self.thread = Some(child.to_owned());
            self.model_provider = Some(fork.source.provider.clone());
            self.fork = None;
            return Ok(Vec::new());
        }
        fork.child = Some(child.to_owned());
        let id = self.call(Call::SideChatGoal);
        Ok(vec![CodexInput::side_chat_goal(id, child)])
    }

    pub(super) fn check_side_chat_goal(&mut self, result: &Value) -> Result<Vec<String>, String> {
        if result.get("goal") != Some(&Value::Null) {
            return Err(unverified(self.writable_fork()));
        }
        let fork = self
            .fork
            .take()
            .ok_or_else(|| unverified(self.writable_fork()))?;
        self.thread = Some(fork.child.ok_or_else(|| unverified(self.writable_fork()))?);
        self.model_provider = Some(fork.source.provider);
        Ok(Vec::new())
    }
}

impl Fork {
    fn matches(&self, result: &Value, child: &str, folder: &Path) -> bool {
        let thread = &result["thread"];
        let turns = thread["turns"].as_array();
        let last = turns.and_then(|turns| turns.last());
        child != self.source.session
            && thread["forkedFromId"] == self.source.session
            && last
                .is_some_and(|turn| turn["id"] == self.source.turn && turn["status"] == "completed")
            && result["model"] == self.source.model.as_str()
            && result["modelProvider"] == self.source.provider
            && result["cwd"]
                .as_str()
                .is_some_and(|cwd| Path::new(cwd) == folder)
            && result["approvalPolicy"] == "never"
    }
}

fn matches_policy(result: &Value, folder: &Path, writable: bool) -> bool {
    let sandbox = &result["sandbox"];
    if sandbox["networkAccess"] != false {
        return false;
    }
    if !writable {
        return sandbox["type"] == "readOnly";
    }
    sandbox["type"] == "workspaceWrite"
        && sandbox["writableRoots"].as_array().is_some_and(Vec::is_empty)
        && sandbox["excludeTmpdirEnvVar"] == true
        && sandbox["excludeSlashTmp"] == true
        && result["runtimeWorkspaceRoots"].as_array().is_some_and(|roots| {
            matches!(roots.as_slice(), [root] if root.as_str().is_some_and(|root| Path::new(root) == folder))
        })
}

fn unverified(writable: bool) -> String {
    if writable {
        "Codex could not verify the selected turn and worktree policy for this writable fork."
    } else {
        "Codex could not verify the selected turn and read-only policy for this side chat."
    }
    .to_owned()
}
