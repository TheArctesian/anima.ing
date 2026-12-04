//! The read-only calls for a person-started side chat.

use std::path::Path;

use serde_json::{Map, Value, json};

use super::{CodexInput, CodexMethod, CodexTurn, Model, Prompt, call, input};

impl CodexInput {
    /// Reads the effective configuration for the intended folder before it can start tools.
    #[must_use]
    pub fn side_chat_config(id: i64, folder: &Path) -> String {
        call(
            id,
            CodexMethod::ConfigRead,
            &json!({
                "cwd": folder.to_string_lossy(),
                "includeLayers": false,
            }),
        )
    }

    /// Forks at one completed turn. The child receives a read-only sandbox with no escalation.
    #[must_use]
    pub fn side_chat(id: i64, source: CodexTurn<'_>, folder: &Path, model: &Model) -> String {
        let projects: Map<String, Value> = folder
            .ancestors()
            .map(|scope| {
                (
                    scope.to_string_lossy().into_owned(),
                    json!({"trust_level": "untrusted"}),
                )
            })
            .collect();
        call(
            id,
            CodexMethod::ThreadFork,
            &json!({
                "threadId": source.thread,
                "lastTurnId": source.turn,
                "cwd": folder.to_string_lossy(),
                "model": model.as_str(),
                "sandbox": "read-only",
                "approvalPolicy": "never",
                "config": {
                    "features": {
                        "goals": false, "hooks": false, "plugins": false, "apps": false,
                        "browser_use": false, "computer_use": false,
                        "skill_mcp_dependency_install": false,
                    },
                    "projects": projects,
                    "notify": [],
                    "web_search": "disabled",
                    "browser_use": {"enabled": false},
                    "computer_use": {"enabled": false},
                },
            }),
        )
    }

    #[must_use]
    pub fn side_chat_goal(id: i64, thread: &str) -> String {
        call(id, CodexMethod::ThreadGoalGet, &json!({"threadId": thread}))
    }

    /// Each side-chat turn explicitly keeps the read-only sandbox and its refusal of escalation.
    #[must_use]
    pub fn side_chat_turn(id: i64, thread: &str, prompt: &Prompt) -> String {
        call(
            id,
            CodexMethod::TurnStart,
            &json!({
                "threadId": thread,
                "input": input(prompt),
                "approvalPolicy": "never",
                "sandboxPolicy": {"type": "readOnly", "networkAccess": false},
            }),
        )
    }
}
