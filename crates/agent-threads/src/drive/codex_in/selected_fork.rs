//! An operator-started writable fork in a separate registered worktree.

use std::path::Path;

use serde_json::json;

use super::{CodexInput, CodexMethod, CodexTurn, Model, Prompt, call, input};

impl CodexInput {
    #[must_use]
    pub fn selected_fork(
        id: i64,
        source: CodexTurn<'_>,
        folder: &Path,
        (model, provider): (&Model, &str),
    ) -> String {
        call(
            id,
            CodexMethod::ThreadFork,
            &json!({
                "threadId": source.thread,
                "lastTurnId": source.turn,
                "cwd": folder.to_string_lossy(),
                "model": model.as_str(),
                "modelProvider": provider,
                "sandbox": "workspace-write",
                "approvalPolicy": "never",
                "excludeTurns": false,
                "config": {
                    "features": {
                        "goals": false, "hooks": false, "plugins": false, "apps": false,
                        "browser_use": false, "computer_use": false,
                        "skill_mcp_dependency_install": false,
                    },
                    "sandbox_workspace_write": {
                    "network_access": false, "exclude_tmpdir_env_var": true, "exclude_slash_tmp": true,
                },
                    "memories": {"generate_memories": false, "use_memories": false},
                "notify": [],
                    "web_search": "disabled",
                    "browser_use": {"enabled": false},
                    "computer_use": {"enabled": false},
                },
            }),
        )
    }

    #[must_use]
    pub fn selected_fork_turn(id: i64, thread: &str, prompt: &Prompt) -> String {
        call(
            id,
            CodexMethod::TurnStart,
            &json!({
                "threadId": thread,
                "input": input(prompt),
                "approvalPolicy": "never",
                "sandboxPolicy": {
                    "type": "workspaceWrite", "writableRoots": [], "networkAccess": false,
                    "excludeTmpdirEnvVar": true, "excludeSlashTmp": true,
                },
            }),
        )
    }
}
