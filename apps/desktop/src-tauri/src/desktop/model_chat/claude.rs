//! Chat with Claude through the person's own sign-in (CHAT-039): the unchanged Claude Code of this
//! computer answers one message with no tool, no settings and no saved session. Its sign-in stays
//! with it: this module never reads, copies or logs a token, a message or an answer.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anima_cli::model_address::chat::{ChatMessage, ChatRole};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};
use tokio::process::Command;

const PREFIX: &str = "@claude/";
/// The names that Claude Code keeps for the newest model of each family.
const MODELS: [&str; 4] = ["opus", "sonnet", "haiku", "fable"];
const CONTEXT: u32 = 200_000;
/// Where Claude Code is often installed, for a login shell that gave no `PATH`.
const USUAL: [&str; 6] = [
    ".local/bin",
    ".claude/local",
    ".bun/bin",
    ".npm-global/bin",
    ".volta/bin",
    ".nix-profile/bin",
];
const SIGN_IN_PATIENCE: Duration = Duration::from_secs(10);
/// The longest silence between two lines of an answer.
const SILENCE: Duration = Duration::from_secs(300);
/// What the person wrote goes over standard input only: other users can read the arguments of a program.
const SYSTEM: &str = "You are a helpful assistant in a chat window. You have no tools. What the person asks now \
follows the line \"Message:\". A JSON object may stand before that line: \"instructions\" holds what the person set \
for every reply, and \"earlier\" holds the earlier messages of this conversation. Follow the instructions, use the \
earlier messages as context, and answer only what follows the line.";
/// Claude Code takes a text that starts with a slash as a command of its own, so this line stands before each one.
const HEAD: &str = "Message:\n";

/// Why there is no answer: a fixed code for the page, never the words of the program.
pub(super) type Refusal = &'static str;
const FAILED: Refusal = "account_failed";
const SIGNED_OUT: Refusal = "account_signed_out";
const LIMIT: Refusal = "account_limit";
/// Claude Code offered a tool, or did not use the sign-in of the person.
const NOT_PLAIN: Refusal = "account_not_plain";

/// The name Claude Code gives the model `id`; `None` when `id` is not one of [`MODELS`].
pub(super) fn target(id: &str) -> Option<&'static str> {
    let name = id.strip_prefix(PREFIX)?;
    MODELS.into_iter().find(|model| *model == name)
}

/// Whether `id` belongs to this module, also when it names no model.
pub(super) fn reserved(id: &str) -> bool {
    id.starts_with(PREFIX)
}

async fn program() -> Option<(PathBuf, std::ffi::OsString)> {
    let mut folders = crate::command_line::path_folders().await;
    if let Some(home) = std::env::home_dir() {
        folders.extend(USUAL.iter().map(|below| home.join(below)));
    }
    folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    folders.retain(|folder| folder.is_absolute());
    let found = folders
        .iter()
        .map(|folder| folder.join("claude"))
        .find(|file| executable(file))?;
    // A copy from npm is a script that looks for `node` on the `PATH`.
    Some((found, std::env::join_paths(&folders).ok()?))
}

fn executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::metadata(file)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
}

/// A variable that would replace the sign-in of the person, or change what Claude Code loads.
fn withheld(name: &str) -> bool {
    name != "CLAUDE_CONFIG_DIR" && (name.starts_with("ANTHROPIC_") || name.starts_with("CLAUDE"))
}

fn command((program, path): &(PathBuf, std::ffi::OsString)) -> Command {
    let mut command = Command::new(program);
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(withheld) {
            command.env_remove(name);
        }
    }
    command
        .env("PATH", path)
        .env("DISABLE_AUTOUPDATER", "1")
        // Else `@` and a path, also in the text of an attached file, sends that file of this computer.
        .env("CLAUDE_CODE_DISABLE_ATTACHMENTS", "1")
        // Else the answer after a broken stream comes in one piece that is no stream event.
        .env("CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK", "1")
        .current_dir(std::env::temp_dir())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

/// The models of the Claude sign-in of this computer; none when Claude Code is absent or signed out.
pub(super) async fn models() -> Vec<Value> {
    let Some(program) = program().await else {
        return Vec::new();
    };
    let asked = command(&program)
        .args(["auth", "status"])
        .stdin(Stdio::null())
        .output();
    let Ok(Ok(answer)) = tokio::time::timeout(SIGN_IN_PATIENCE, asked).await else {
        return Vec::new();
    };
    if !on_plan(&answer.stdout) {
        return Vec::new();
    }
    MODELS
        .iter()
        .map(|name| json!({"id": format!("{PREFIX}{name}"), "context": CONTEXT, "capabilities": ["vision"]}))
        .collect()
}

fn on_plan(status: &[u8]) -> bool {
    serde_json::from_slice::<Value>(status)
        .is_ok_and(|status| status["loggedIn"] == true && status["authMethod"] == "claude.ai")
}

/// The one line that Claude Code reads. `images` are checked `data:` addresses.
fn request(mut messages: Vec<ChatMessage>, images: &[String]) -> Option<String> {
    let asked = messages
        .pop()
        .filter(|last| matches!(last.role, ChatRole::User))?;
    let instructions = messages
        .first()
        .is_some_and(|first| matches!(first.role, ChatRole::System))
        .then(|| messages.remove(0).content);
    let mut content = Vec::new();
    if instructions.is_some() || !messages.is_empty() {
        let setting = json!({"instructions": instructions, "earlier": messages});
        content.push(json!({"type": "text", "text": setting.to_string()}));
    }
    content.push(json!({"type": "text", "text": format!("{HEAD}{}", asked.content)}));
    for image in images {
        let (kind, data) = image.strip_prefix("data:")?.split_once(";base64,")?;
        content.push(json!({"type": "image", "source": {"type": "base64", "media_type": kind, "data": data}}));
    }
    let line = json!({"type": "user", "message": {"role": "user", "content": content}});
    Some(format!("{line}\n"))
}

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Other,
    /// Claude Code started with no tool and on the sign-in of the person.
    Plain,
    MessageStart,
    Text(String),
    MessageStop,
    Done,
}

fn event(line: &str) -> Result<Event, Refusal> {
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        return Ok(Event::Other);
    };
    let none = |list: &Value| list.as_array().is_some_and(Vec::is_empty);
    match event["type"].as_str() {
        Some("system") if event["subtype"] == "init" => {
            if none(&event["tools"])
                && none(&event["mcp_servers"])
                && event["apiKeySource"] == "none"
            {
                Ok(Event::Plain)
            } else {
                Err(NOT_PLAIN)
            }
        }
        Some("stream_event") => Ok(stream_event(&event["event"])),
        Some("assistant") => match event["error"].as_str() {
            None => Ok(Event::Other),
            Some("rate_limit" | "billing_error") => Err(LIMIT),
            Some("authentication_failed") => Err(SIGNED_OUT),
            Some(_) => Err(FAILED),
        },
        Some("result") if event["is_error"] == false => Ok(Event::Done),
        Some("result") => Err(FAILED),
        _ => Ok(Event::Other),
    }
}

fn stream_event(event: &Value) -> Event {
    match event["type"].as_str() {
        Some("message_start") => Event::MessageStart,
        Some("message_stop") => Event::MessageStop,
        _ if event["delta"]["type"] == "text_delta" => event["delta"]["text"]
            .as_str()
            .map_or(Event::Other, |text| Event::Text(text.to_owned())),
        _ => Event::Other,
    }
}

/// Streams one answer. When the future is dropped, or `emit` returns false, Claude Code stops.
pub(super) async fn send(
    model: &'static str,
    messages: Vec<ChatMessage>,
    images: &[String],
    emit: impl Fn(String) -> bool,
) -> Result<(), Refusal> {
    let line = request(messages, images).ok_or(FAILED)?;
    let program = program().await.ok_or(SIGNED_OUT)?;
    let mut child = command(&program)
        .args(["-p", "--model", model, "--tools", ""])
        .args(["--disallowedTools", "mcp__*", "--strict-mcp-config"])
        .args(["--setting-sources", "", "--disable-slash-commands"])
        .args(["--no-session-persistence", "--system-prompt", SYSTEM])
        .args(["--input-format", "stream-json"])
        .args(["--output-format", "stream-json"])
        .args(["--verbose", "--include-partial-messages"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| FAILED)?;
    let input = child.stdin.take().ok_or(FAILED)?;
    let output = child.stdout.take().ok_or(FAILED)?;
    converse(&line, input, output, emit).await
}

/// Gives `line` to the program and passes the text of its answer on.
async fn converse(
    line: &str,
    mut input: impl AsyncWrite + Unpin,
    output: impl AsyncRead + Unpin,
    emit: impl Fn(String) -> bool,
) -> Result<(), Refusal> {
    // The answer alone decides: a program that ends early closes its input, and says why on its output.
    let written = async move {
        let _written = input.write_all(line.as_bytes()).await;
        drop(input);
        std::future::pending().await
    };
    tokio::select! {
        answer = answered(output, emit) => answer,
        never = written => never,
    }
}

async fn answered(
    output: impl AsyncRead + Unpin,
    emit: impl Fn(String) -> bool,
) -> Result<(), Refusal> {
    let mut lines = BufReader::new(output).lines();
    let mut plain = false;
    // Whether text was passed on of a message that has not ended.
    let mut begun = false;
    loop {
        let line = tokio::time::timeout(SILENCE, lines.next_line())
            .await
            .map_err(|_| FAILED)?
            .map_err(|_| FAILED)?
            .ok_or(FAILED)?;
        match event(&line)? {
            // Claude Code asks again after a broken stream; the text that already went out would stand twice.
            Event::MessageStart if begun => return Err(FAILED),
            Event::MessageStart | Event::Other => {}
            Event::Plain => plain = true,
            Event::MessageStop => begun = false,
            Event::Text(_) if !plain => return Err(NOT_PLAIN),
            Event::Text(text) => {
                begun = true;
                if !emit(text) {
                    return Ok(());
                }
            }
            Event::Done => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
