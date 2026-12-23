//! Chat with `ChatGPT` through the person's own sign-in (CHAT-039): the unchanged Codex of this
//! computer answers one message with no tool and no saved session. Its sign-in stays with it: this
//! module never reads, copies or logs a token, a message or an answer.

use std::process::Stdio;

use anima_cli::model_address::chat::{ChatMessage, ChatRole};
use serde_json::{Value, json};

use super::program::{self, Refusal};

mod launch;
mod wire;

const PREFIX: &str = "@chatgpt/";
const SYSTEM: &str = "You are a helpful assistant in a chat window. You have no tools, and you cannot see the \
computer of the person. Answer the last message of the person, with the earlier messages as context.";

const FAILED: Refusal = "chatgpt_failed";
const SIGNED_OUT: Refusal = "chatgpt_signed_out";
const LIMIT: Refusal = "chatgpt_limit";
/// Codex used a tool, or did not use the `ChatGPT` sign-in of the person.
const NOT_PLAIN: Refusal = "chatgpt_not_plain";

/// The name Codex gives the model `id`; `None` when `id` does not belong to this module.
pub(super) fn target(id: &str) -> Option<&str> {
    id.strip_prefix(PREFIX)
}

/// The models of the `ChatGPT` sign-in of this computer; none when Codex is absent, signed out or
/// signed in with an API key.
pub(super) async fn models() -> Vec<Value> {
    offered().await.unwrap_or_default()
}

async fn offered() -> Option<Vec<Value>> {
    let program = program::find("codex").await?;
    let folder = tempfile::tempdir().ok()?;
    let (status, catalogue) = tokio::join!(
        launch::printed(&program, folder.path(), &["login", "status"]),
        launch::catalogue(&program, folder.path()),
    );
    on_plan(&status?).then_some(())?;
    Some(listed(&catalogue?).map(row).collect())
}

fn on_plan(status: &str) -> bool {
    status
        .lines()
        .any(|line| line.trim() == "Logged in using ChatGPT")
}

/// The models of `catalogue` that Codex shows to a person.
fn listed(catalogue: &Value) -> impl Iterator<Item = &Value> {
    catalogue["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|model| model["visibility"] == "list" && model["slug"].is_string())
}

fn row(model: &Value) -> Value {
    let sees = model["input_modalities"]
        .as_array()
        .is_some_and(|kinds| kinds.contains(&json!("image")));
    let capabilities: &[&str] = if sees { &["vision"] } else { &[] };
    let id = format!("{PREFIX}{}", model["slug"].as_str().unwrap_or_default());
    json!({"id": id, "context": model["context_window"], "capabilities": capabilities})
}

/// The conversation as the items of a history. `images` belong to the last message.
fn history(messages: Vec<ChatMessage>, images: &[String]) -> Option<Vec<Value>> {
    messages
        .last()
        .filter(|last| matches!(last.role, ChatRole::User))?;
    let mut items: Vec<Value> = messages
        .into_iter()
        .map(|message| {
            let (role, kind) = match message.role {
                ChatRole::System => ("developer", "input_text"),
                ChatRole::User => ("user", "input_text"),
                ChatRole::Assistant => ("assistant", "output_text"),
            };
            let content = json!([{"type": kind, "text": message.content}]);
            json!({"type": "message", "role": role, "content": content})
        })
        .collect();
    let last = items.last_mut()?["content"].as_array_mut()?;
    last.extend(
        images
            .iter()
            .map(|image| json!({"type": "input_image", "image_url": image})),
    );
    Some(items)
}

/// Streams one answer. When the future is dropped, or `emit` returns false, Codex stops.
pub(super) async fn send(
    model: &str,
    messages: Vec<ChatMessage>,
    images: &[String],
    emit: impl Fn(String) -> bool,
) -> Result<(), Refusal> {
    let history = history(messages, images).ok_or(FAILED)?;
    let program = program::find("codex").await.ok_or(SIGNED_OUT)?;
    let folder = tempfile::tempdir().map_err(|_| FAILED)?;
    let (features, catalogue) = tokio::join!(
        launch::printed(&program, folder.path(), &["features", "list"]),
        launch::catalogue(&program, folder.path()),
    );
    let (features, catalogue) = (features.ok_or(NOT_PLAIN)?, catalogue.ok_or(NOT_PLAIN)?);
    let effort = listed(&catalogue)
        .find(|listed| listed["slug"] == model)
        .map(|listed| listed["default_reasoning_level"].clone())
        .ok_or(FAILED)?;
    let without_tools = launch::without_tools(catalogue).ok_or(NOT_PLAIN)?;
    let file = folder.path().join("models.json");
    tokio::fs::write(&file, without_tools.to_string())
        .await
        .map_err(|_| FAILED)?;
    let arguments = launch::arguments(&launch::features(&features), &file).ok_or(NOT_PLAIN)?;
    let mut child = launch::command(&program, folder.path())
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| FAILED)?;
    let input = child.stdin.take().ok_or(FAILED)?;
    let output = child.stdout.take().ok_or(FAILED)?;
    let question = wire::Question {
        model: model.to_owned(),
        effort,
        system: SYSTEM,
        history,
    };
    wire::Wire::new(input, output).answer(question, emit).await
}

#[cfg(test)]
mod tests;
