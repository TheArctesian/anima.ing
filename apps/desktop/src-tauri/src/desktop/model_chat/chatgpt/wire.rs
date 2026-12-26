//! One conversation with `codex app-server`: JSON lines, a start with no tool, then one answer.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader, Lines,
};

use super::{FAILED, LIMIT, NOT_PLAIN, Refusal, SIGNED_OUT};

/// The longest silence between two lines, and the longest wait for Codex to read one.
const SILENCE: Duration = Duration::from_secs(300);

/// What one answer needs. `history` ends with the message that the person sends now.
pub(super) struct Question {
    pub model: String,
    pub effort: Value,
    pub system: &'static str,
    pub history: Vec<Value>,
}

pub(super) struct Wire<I, O> {
    input: I,
    lines: Lines<BufReader<O>>,
    asked: u64,
}

impl<I: AsyncWrite + Unpin, O: AsyncRead + Unpin> Wire<I, O> {
    pub fn new(input: I, output: O) -> Self {
        let lines = BufReader::new(output).lines();
        Self {
            input,
            lines,
            asked: 0,
        }
    }

    /// Streams the answer to `question`. It ends when `emit` returns false.
    pub async fn answer(
        mut self,
        question: Question,
        emit: impl Fn(String) -> bool,
    ) -> Result<(), Refusal> {
        let thread = self.start(&question).await?;
        // As history and not as a prompt: in a prompt Codex opens each skill that `$name` names.
        let given = json!({"threadId": thread, "items": question.history});
        self.call("thread/inject_items", given).await?;
        let turn = json!({"threadId": thread, "input": [], "effort": question.effort});
        self.call("turn/start", turn).await?;
        let mut answer = Answer::default();
        loop {
            match answer.hear(&self.next().await?)? {
                Heard::Nothing => {}
                Heard::Text(text) if emit(text.clone()) => {}
                Heard::Text(_) | Heard::End => return Ok(()),
            }
        }
    }

    async fn start(&mut self, question: &Question) -> Result<Value, Refusal> {
        let client =
            json!({"name": "anima", "title": "Anima", "version": env!("CARGO_PKG_VERSION")});
        let hello = json!({"clientInfo": client, "capabilities": {"experimentalApi": true}});
        self.call("initialize", hello).await?;
        self.say(&json!({"method": "initialized"})).await?;
        let account = self.call("account/read", json!({})).await?;
        match account["account"]["type"].as_str() {
            Some("chatgpt") => {}
            Some(_) => return Err(NOT_PLAIN),
            None => return Err(SIGNED_OUT),
        }
        let settings = self.call("config/read", json!({})).await?;
        let started = self
            .call("thread/start", thread(question, &settings["config"]))
            .await?;
        match &started["thread"]["id"] {
            id @ Value::String(_) => Ok(id.clone()),
            _ => Err(FAILED),
        }
    }

    async fn call(&mut self, method: &str, params: Value) -> Result<Value, Refusal> {
        self.asked += 1;
        let id = self.asked;
        self.say(&json!({"id": id, "method": method, "params": params}))
            .await?;
        loop {
            let mut line = self.next().await?;
            plain(&line)?;
            if line["id"] == id {
                return match line.get_mut("result") {
                    Some(result) => Ok(result.take()),
                    None => Err(FAILED),
                };
            }
        }
    }

    async fn say(&mut self, message: &Value) -> Result<(), Refusal> {
        let line = format!("{message}\n");
        let written = async {
            self.input.write_all(line.as_bytes()).await?;
            self.input.flush().await
        };
        match tokio::time::timeout(SILENCE, written).await {
            Ok(Ok(())) => Ok(()),
            _ => Err(FAILED),
        }
    }

    async fn next(&mut self) -> Result<Value, Refusal> {
        let line = tokio::time::timeout(SILENCE, self.lines.next_line())
            .await
            .map_err(|_| FAILED)?
            .map_err(|_| FAILED)?
            .ok_or(FAILED)?;
        serde_json::from_str(&line).map_err(|_| FAILED)
    }
}

/// The start of a thread that is not saved, has no access to this computer and starts no MCP server.
fn thread(question: &Question, settings: &Value) -> Value {
    let servers: serde_json::Map<String, Value> = settings["mcp_servers"]
        .as_object()
        .into_iter()
        .flat_map(serde_json::Map::keys)
        .map(|name| (name.clone(), json!({"enabled": false})))
        .collect();
    json!({
        "model": question.model,
        "modelProvider": "openai",
        "ephemeral": true,
        "environments": [],
        "sandbox": "read-only",
        "approvalPolicy": "never",
        "baseInstructions": question.system,
        "developerInstructions": "",
        "config": {"mcp_servers": servers},
    })
}

/// Codex does not list its tools. What it does with one shows: a question to this side, a step
/// that is no text, or the start of an MCP server.
fn plain(line: &Value) -> Result<(), Refusal> {
    let method = line["method"].as_str();
    let step = line["params"]["item"]["type"].as_str();
    let refused = match method {
        Some(_) if line.get("id").is_some() => true,
        Some("mcpServer/startupStatus/updated") => true,
        Some("item/started" | "item/completed") => {
            !matches!(step, Some("userMessage" | "agentMessage" | "reasoning"))
        }
        _ => false,
    };
    if refused { Err(NOT_PLAIN) } else { Ok(()) }
}

#[derive(Debug, PartialEq, Eq)]
enum Heard {
    Nothing,
    Text(String),
    End,
}

#[derive(Default)]
struct Answer {
    /// Whether text was passed on of a message that has not ended.
    begun: bool,
    /// Whether a message ended, so that the next one starts a paragraph.
    ended: bool,
}

impl Answer {
    fn hear(&mut self, line: &Value) -> Result<Heard, Refusal> {
        plain(line)?;
        let params = &line["params"];
        let message = params["item"]["type"] == "agentMessage";
        match line["method"].as_str() {
            // Codex asks again after a broken stream; the text that already went out would stand twice.
            Some("item/started") if message && self.begun => Err(FAILED),
            Some("error") if self.begun => Err(failure(&params["error"])),
            Some("item/completed") if message => {
                self.ended |= std::mem::take(&mut self.begun);
                Ok(Heard::Nothing)
            }
            Some("item/agentMessage/delta") => {
                let text = params["delta"].as_str().ok_or(FAILED)?;
                let gap = if !self.begun && self.ended {
                    "\n\n"
                } else {
                    ""
                };
                self.begun = true;
                Ok(Heard::Text(format!("{gap}{text}")))
            }
            Some("turn/completed") if params["turn"]["status"] == "completed" => Ok(Heard::End),
            Some("turn/completed") => Err(failure(&params["turn"]["error"])),
            _ => Ok(Heard::Nothing),
        }
    }
}

fn failure(error: &Value) -> Refusal {
    match error["codexErrorInfo"].as_str() {
        Some("usageLimitExceeded" | "rateLimitExceeded" | "sessionBudgetExceeded") => LIMIT,
        Some("unauthorized") => SIGNED_OUT,
        _ => FAILED,
    }
}

#[cfg(test)]
mod tests;
