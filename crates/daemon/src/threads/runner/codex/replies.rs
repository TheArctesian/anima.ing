//! Replies to the calls of this Codex app server.

use agent_threads::drive::{CodexInput, CodexPlace, Model};
use serde_json::Value;

use super::{Call, Codex};

/// Why a lead does not start in a Codex that names a different version than its `--version`.
const NOT_PROVED: &str =
    "This version of Codex is not proved with the tools of a lead, so the lead did not start.";

impl Codex {
    /// The answer to a call of the runner: the lines that follow it, or the text of a fault
    /// that ends the thread.
    ///
    /// # Errors
    /// The text of the fault when the server or its thread did not start.
    pub fn reply(&mut self, id: i64, ok: bool, result: &Value) -> Result<Vec<String>, String> {
        let call = self.calls.remove(&id).unwrap_or(Call::Other);
        if !ok {
            let message = result["message"].as_str().unwrap_or("no reason given");
            return match call {
                Call::Initialize
                | Call::ThreadStart
                | Call::SideChatConfig
                | Call::SideChatFork
                | Call::SideChatGoal => Err(format!("Codex did not start its thread: {message}")),
                Call::TurnStart { .. } => {
                    self.refused_turn = Some(message.to_owned());
                    Ok(Vec::new())
                }
                Call::Other => Ok(Vec::new()),
            };
        }
        match call {
            Call::Initialize => self.initialized(result),
            Call::ThreadStart => self.thread_started(result),
            Call::SideChatConfig if result["sideChatToolsInactive"] == true => {
                Ok(vec![self.ask_to_fork()?])
            }
            Call::SideChatConfig => Err(
                "A read-only side chat needs a folder and account with no enabled MCP servers."
                    .to_owned(),
            ),
            Call::SideChatFork => self.check_fork(result),
            Call::SideChatGoal => self.check_side_chat_goal(result),
            Call::TurnStart { leaves } => {
                self.keeps = self.keeps && !leaves;
                if let Some(turn) = result["turn"]["id"].as_str()
                    && self.ended.as_deref() != Some(turn)
                {
                    self.turn.get_or_insert_with(|| turn.to_owned());
                }
                Ok(Vec::new())
            }
            Call::Other => Ok(Vec::new()),
        }
    }

    /// The answer to `thread/start` or `thread/resume`: the thread is there, so the prompts that
    /// wait for it go. A resume that Codex answers with a different thread ends the start.
    fn thread_started(&mut self, result: &Value) -> Result<Vec<String>, String> {
        let Some(thread) = result["thread"]["id"].as_str() else {
            return Err("Codex gave no ID for its thread.".to_owned());
        };
        if self
            .resume
            .as_deref()
            .is_some_and(|resumed| resumed != thread)
        {
            return Err("Codex did not continue the session it was asked for.".to_owned());
        }
        self.model_provider = result["modelProvider"].as_str().map(str::to_owned);
        if let Some(model) = result["model"]
            .as_str()
            .and_then(|model| Model::new(model).ok())
        {
            self.model = Some(model);
        }
        self.thread = Some(thread.to_owned());
        let queued = std::mem::take(&mut self.queued);
        Ok(queued
            .iter()
            .flat_map(|prompt| self.prompt(prompt))
            .collect())
    }

    fn initialized(&mut self, result: &Value) -> Result<Vec<String>, String> {
        if self.side_chat {
            return Ok(vec![
                CodexInput::initialized(),
                self.read_side_chat_config(),
            ]);
        }
        // THR-041: a folder kept after `resuming` would go to `thread/resume` with no profile.
        if self.resume.is_some() && self.keeps_anima() {
            return Err(super::ResumeRefused.to_string());
        }
        let proved = result["animaInitializeVersion"]
            .as_str()
            .is_some_and(super::supports_tree_mcp);
        let mcp = match self.thread_mcp.take() {
            Some(mcp) if proved => Some(mcp.config),
            Some(mcp) if mcp.required => return Err(NOT_PROVED.to_owned()),
            _ => None,
        };
        self.thread_mcp_sent = mcp.is_some();
        let id = self.call(Call::ThreadStart);
        let account = self.call(Call::Other);
        let limits = self.call(Call::Other);
        let models = self.call(Call::Other);
        let skills = self.call(Call::Other);
        let thread = match &self.resume {
            // TH10 Section 3: `thread/resume` in a second process continues the thread.
            Some(resumed) => CodexInput::thread_resume(id, resumed, &self.folder, self.mode),
            None => CodexInput::thread_start(
                id,
                CodexPlace {
                    folder: &self.folder,
                    kept: self.kept.as_ref(),
                    mcp: mcp.as_ref(),
                },
                self.mode,
                self.model.as_ref(),
            ),
        };
        Ok(vec![
            CodexInput::initialized(),
            thread,
            // The account and its limits stay at the machine (THR-051, THR-132).
            CodexInput::account_read(account),
            CodexInput::account_limits_read(limits),
            CodexInput::model_list(models),
            CodexInput::skills_list(skills, &self.folder),
        ])
    }
}
