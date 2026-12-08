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

impl Codex {
    pub(in crate::threads::runner) fn for_side_chat(mut self, source: ForkSource) -> Self {
        self.side_chat = true;
        self.fork = Some(Fork {
            source,
            child: None,
        });
        self
    }

    pub(in crate::threads::runner) fn side_chat_model(&self) -> Option<Model> {
        self.changed.model.clone().or_else(|| self.model.clone())
    }

    pub(in crate::threads::runner) fn reject_side_chat(&mut self) {
        self.thread = None;
        self.fork = None;
    }

    pub(in crate::threads::runner) fn recover_side_chat(&mut self) {
        self.side_chat = true;
    }

    pub(in crate::threads::runner) fn waiting_for_side_chat(&self) -> bool {
        self.side_chat && self.thread.is_none()
    }

    pub(super) fn read_side_chat_config(&mut self) -> String {
        let id = self.call(Call::SideChatConfig);
        CodexInput::side_chat_config(id, &self.folder)
    }

    pub(super) fn ask_to_fork(&mut self) -> Result<String, String> {
        let id = self.call(Call::SideChatFork);
        let source = &self.fork.as_ref().ok_or_else(unverified)?.source;
        let boundary = CodexTurn {
            thread: &source.session,
            turn: &source.turn,
        };
        Ok(CodexInput::side_chat(
            id,
            boundary,
            &self.folder,
            &source.model,
        ))
    }

    pub(super) fn check_fork(&mut self, result: &Value) -> Result<Vec<String>, String> {
        let id = self.call(Call::SideChatGoal);
        let fork = self.fork.as_mut().ok_or_else(unverified)?;
        let thread = &result["thread"];
        let child = thread["id"]
            .as_str()
            .filter(|value| !value.is_empty())
            .ok_or_else(unverified)?;
        if !fork.matches(result, child, &self.folder) {
            return Err(unverified());
        }
        fork.child = Some(child.to_owned());
        Ok(vec![CodexInput::side_chat_goal(id, child)])
    }

    pub(super) fn check_side_chat_goal(&mut self, result: &Value) -> Result<Vec<String>, String> {
        if result.get("goal") != Some(&Value::Null) {
            return Err(unverified());
        }
        let fork = self.fork.take().ok_or_else(unverified)?;
        self.thread = Some(fork.child.ok_or_else(unverified)?);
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
            && result["sandbox"]["type"] == "readOnly"
            && result["sandbox"]["networkAccess"] == false
    }
}

fn unverified() -> String {
    "Codex could not verify the selected turn and read-only policy for this side chat.".to_owned()
}
