//! How Codex starts with no tool: each optional feature that it names is off, and its own list of
//! models goes back to it without the tools of each model (measured with Codex 0.177.1).

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::process::Command;

use super::super::program::Program;

const PATIENCE: Duration = Duration::from_secs(10);

/// The settings of the person that would add a tool, a text or a program of their own.
const SETTINGS: [&str; 15] = [
    "model_provider=\"openai\"",
    "web_search=\"disabled\"",
    "notify=[]",
    "developer_instructions=\"\"",
    "project_doc_max_bytes=0",
    "include_environment_context=false",
    "include_permissions_instructions=false",
    "include_collaboration_mode_instructions=false",
    "include_apps_instructions=false",
    "skills.include_instructions=false",
    "skills.bundled.enabled=false",
    "tools.experimental_request_user_input={enabled=false}",
    "analytics.enabled=false",
    "history.persistence=\"none\"",
    "check_for_update_on_startup=false",
];

/// A variable that would replace the sign-in of the person, or change what Codex loads.
pub(super) fn withheld(name: &str) -> bool {
    name != "CODEX_HOME" && (name.starts_with("OPENAI_") || name.starts_with("CODEX_"))
}

/// `folder` is empty or holds only what this module wrote, so no project adds its settings.
pub(super) fn command(program: &Program, folder: &Path) -> Command {
    let mut command = Command::new(&program.file);
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(withheld) {
            command.env_remove(name);
        }
    }
    command
        .env("PATH", &program.path)
        .current_dir(folder)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

/// What Codex prints for `args`, on both of its outputs.
pub(super) async fn printed(program: &Program, folder: &Path, args: &[&str]) -> Option<String> {
    let mut asked = command(program, folder);
    let asked = asked.args(args).stderr(Stdio::piped()).output();
    let answer = tokio::time::timeout(PATIENCE, asked).await.ok()?.ok()?;
    if !answer.status.success() {
        return None;
    }
    let mut text = String::from_utf8(answer.stdout).ok()?;
    text.push_str(&String::from_utf8_lossy(&answer.stderr));
    Some(text)
}

/// The list of models that Codex holds, as it prints it.
pub(super) async fn catalogue(program: &Program, folder: &Path) -> Option<Value> {
    let text = printed(program, folder, &["debug", "models"]).await?;
    // A warning can follow the list on the other output.
    serde_json::Deserializer::from_str(&text)
        .into_iter::<Value>()
        .next()?
        .ok()
}

/// The names of the features that are on in `list`, the answer of `codex features list`.
pub(super) fn features(list: &str) -> Vec<&str> {
    list.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [name, stage @ .., "true"] = words.as_slice() else {
                return None;
            };
            let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            (plain && !stage.is_empty() && !stage.contains(&"removed")).then_some(*name)
        })
        .collect()
}

/// `catalogue` with no tool for any model.
pub(super) fn without_tools(mut catalogue: Value) -> Option<Value> {
    for model in catalogue["models"].as_array_mut()? {
        let model = model.as_object_mut()?;
        model.retain(|name, _| !name.starts_with("multi_agent"));
        model.extend([
            ("shell_type".into(), json!("disabled")),
            ("apply_patch_tool_type".into(), Value::Null),
            ("tool_mode".into(), Value::Null),
            ("experimental_supported_tools".into(), json!([])),
            ("supports_search_tool".into(), json!(false)),
        ]);
    }
    Some(catalogue)
}

/// The arguments of the start; `None` when Codex does not say which features it has.
pub(super) fn arguments(features: &[&str], catalogue: &Path) -> Option<Vec<String>> {
    if features.is_empty() {
        return None;
    }
    let file = serde_json::to_string(catalogue.to_str()?).ok()?;
    let mut arguments = vec!["app-server".to_owned()];
    let off = features.iter().map(|name| format!("features.{name}=false"));
    let settings = SETTINGS.iter().map(|&setting| setting.to_owned());
    for setting in settings
        .chain(off)
        .chain([format!("model_catalog_json={file}")])
    {
        arguments.extend(["-c".to_owned(), setting]);
    }
    Some(arguments)
}
