//! `OpenCode`, measured with `OpenCode` 2.7.0 (TH262).

use std::path::PathBuf;

use crate::{
    drive::{DriveEvent, Mode, Model, ModelChoice},
    held,
};
use serde_json::{Value, json};

use super::{AcpAgent, ModeCall, Variables, asks_for_sign_in};

/// The agent of `OpenCode` in which each thread runs. The rules of Ask are those of this agent
/// and of the agents that it can start.
const AGENT: &str = "build";

/// The agents that come with `OpenCode` and that [`AGENT`] can start.
const STARTED: [&str; 2] = ["general", "explore"];

pub static OPENCODE: AcpAgent = AcpAgent {
    name: "OpenCode",
    key: "opencode",
    args: &["acp"],
    mode,
    hooks: None,
    takes: variable,
    sets: variables,
    asks_in: Some(&["2.7.0"]),
    lead: Some("Message:"),
    signed_out: |error| asks_for_sign_in(error) || error["data"]["errorName"] == "CatalogNotReady",
    signs_in: Some("auth login"),
    model_option: "model",
    effort_option: "effort",
    models,
    late_input: true,
    models_in_session: true,
    fixed: "Start a new OpenCode thread to change permissions.",
    compacts: "OpenCode compacts a thread by itself.",
};

/// The program has no option for its permissions: it gets them at its start ([`variables`]), and
/// confirms only its agent. Plan asks too, but its refusals were not measured for each tool.
fn mode(mode: Mode) -> Option<ModeCall> {
    match mode {
        Mode::Ask | Mode::FullAccess => Some(ModeCall::Option {
            id: "mode",
            value: AGENT,
            with: &[],
        }),
        Mode::AcceptEdits | Mode::Plan => None,
    }
}

/// A variable of `OpenCode` can give it rules, a different server or a made model. So only these
/// stay: the key of the person, where their settings are, and the names that hold it back.
fn variable(name: &str) -> bool {
    !name.starts_with("OPENCODE_")
        || matches!(
            name,
            "OPENCODE_API_KEY"
                | "OPENCODE_CONFIG"
                | "OPENCODE_CONFIG_DIR"
                | "OPENCODE_DISABLE_CLAUDE_CODE"
                | "OPENCODE_DISABLE_CLAUDE_CODE_PROMPT"
                | "OPENCODE_DISABLE_CLAUDE_CODE_SKILLS"
        )
}

/// With no sign-in, `OpenCode` would send the prompt to free models of its vendor, so those are
/// off in each mode.
///
/// In Ask, it reads no settings of the repository: they can start a program when the session
/// opens, and name an agent that asks nothing. The settings here come after those of the person,
/// and the last rule that fits wins.
fn variables(mode: Mode, instructions: &[PathBuf]) -> Variables {
    let mut set = vec![
        ("OPENCODE_DISABLE_FREE_MODELS", "1".to_owned()),
        ("OPENCODE_DISABLE_AUTOUPDATE", "1".to_owned()),
    ];
    if mode != Mode::FullAccess {
        set.push(("OPENCODE_CONFIG_PROJECT_DISABLE", "1".to_owned()));
        set.push(("OPENCODE_CONFIG_CONTENT", asking(instructions).to_string()));
    }
    set
}

/// The settings with which `OpenCode` asks before each act, except a read or a search inside the
/// folder.
fn asking(instructions: &[PathBuf]) -> Value {
    let rule = |action: &str, resource: &str, effect: &str| json!({"action":action, "resource":resource, "effect":effect});
    let mut rules = vec![rule("*", "*", "ask")];
    rules.extend(["read", "glob", "grep", "question"].map(|action| rule(action, "*", "allow")));
    rules.extend(["*.env", "*.env.*"].map(|file| rule("read", file, "ask")));
    // A script asks with its own text and not with the command that it runs. An agent of the person
    // has rules of its own, which come after these.
    rules.extend(["execute", "subagent"].map(|action| rule(action, "*", "deny")));
    rules.extend(STARTED.map(|agent| rule("subagent", agent, "ask")));
    let agents: serde_json::Map<String, Value> = std::iter::once(AGENT)
        .chain(STARTED)
        .map(|agent| (agent.to_owned(), json!({"permissions":rules})))
        .collect();
    json!({
        "default_agent": AGENT,
        "permissions": rules,
        "agents": agents,
        "instructions": instructions.iter().filter_map(|file| plain(file)).collect::<Vec<_>>(),
    })
}

/// A path that `OpenCode` reads as it stands: in its settings, braces name a variable or a file, and
/// the other marks a pattern.
fn plain(file: &std::path::Path) -> Option<&str> {
    file.to_str()
        .filter(|path| !path.contains(['{', '}', '*', '?', '[', ']', '!']))
}

/// The models in the options of a new session. `OpenCode` names the efforts of only one model
/// there, so none is offered.
fn models(answer: &Value) -> Option<DriveEvent> {
    let option = answer["configOptions"]
        .as_array()?
        .iter()
        .find(|option| option["id"] == "model")?;
    let models = option["options"]
        .as_array()?
        .iter()
        .take(200)
        .filter_map(|row| {
            let value = row["value"].as_str()?;
            Model::new(value).ok()?;
            Some(ModelChoice {
                value: value.to_owned(),
                name: held(row["name"].as_str().unwrap_or(value), 1024),
                default: option["currentValue"] == value,
                ..ModelChoice::default()
            })
        })
        .collect();
    Some(DriveEvent::Models { models })
}

#[cfg(test)]
mod tests;
