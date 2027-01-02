//! GitHub Copilot, measured with Copilot 1.0.129 (TH261).

use crate::{
    drive::{DriveEvent, Mode, Model, ModelChoice},
    held,
};
use serde_json::Value;

use super::{AcpAgent, HookFiles, ModeCall, asks_for_sign_in, no_variables};

/// The mode in which Copilot answers a prompt and does not go on by itself. Autopilot turns the
/// questions off, so a thread keeps this one.
const AGENT: &str = "https://agentclientprotocol.com/protocol/session-modes#agent";

pub static COPILOT: AcpAgent = AcpAgent {
    name: "GitHub Copilot",
    key: "copilot",
    args: &["--acp", "--stdio", "--no-auto-update"],
    mode,
    hooks: Some(HookFiles {
        folder: ".github/hooks",
        settings: &[
            ".github/copilot/settings.json",
            ".github/copilot/settings.local.json",
            ".claude/settings.json",
            ".claude/settings.local.json",
        ],
    }),
    takes: variable,
    sets: no_variables,
    asks_in: None,
    lead: Some("Message:"),
    signed_out: asks_for_sign_in,
    signs_in: Some("login"),
    model_option: "model",
    effort_option: "reasoning_effort",
    models,
    late_input: false,
    models_in_session: true,
    fixed: "Start a new GitHub Copilot thread to change permissions.",
    compacts: "GitHub Copilot compacts a thread by itself.",
};

/// Manual permissions for Ask, "allow all" for Full access. The assisted permissions are refused:
/// there a model decides what needs no person. Plan is not measured for each tool.
fn mode(mode: Mode) -> Option<ModeCall> {
    let allow_all = match mode {
        Mode::FullAccess => "on",
        Mode::Ask => "off",
        Mode::AcceptEdits | Mode::Plan => return None,
    };
    Some(ModeCall::Option {
        id: "allow_all",
        value: allow_all,
        with: &[("mode", AGENT)],
    })
}

/// A setting of Copilot in the environment can turn its questions off or give it a different
/// account, and `GIT_DIR` can move the repository whose hooks it runs. Its folders stay, and so do
/// the settings with which a person holds it back.
fn variable(name: &str) -> bool {
    match name {
        "COPILOT_HOME"
        | "COPILOT_CACHE_HOME"
        | "COPILOT_GH_HOST"
        | "COPILOT_ALLOW_PROCESS_SPAWN"
        | "COPILOT_CLI_POLICY_HELPER_FAILURE_MODE"
        | "COPILOT_DISABLE_LOGIN_SHELL_ENV"
        | "COPILOT_PLUGIN_DIR_ONLY" => true,
        "GH_TOKEN" | "GITHUB_TOKEN" | "GIT_DIR" | "GIT_WORK_TREE" => false,
        _ => !name.starts_with("COPILOT_"),
    }
}

/// The models in the answer to `session/new`. Copilot names no effort there, so none is offered.
fn models(answer: &Value) -> Option<DriveEvent> {
    let state = &answer["models"];
    let models = state["availableModels"]
        .as_array()?
        .iter()
        .take(200)
        .filter_map(|row| {
            let value = row["modelId"].as_str()?;
            Model::new(value).ok()?;
            Some(ModelChoice {
                value: value.to_owned(),
                name: held(row["name"].as_str().unwrap_or(value), 1024),
                default: state["currentModelId"].as_str() == Some(value),
                ..ModelChoice::default()
            })
        })
        .collect();
    Some(DriveEvent::Models { models })
}

#[cfg(test)]
mod tests;
