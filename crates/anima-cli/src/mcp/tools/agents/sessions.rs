//! The change tools of Code for an agent (TH211, Section 6.16.1, R-770): import and
//! forget a session, start a new session on a node, and send a prompt to or stop a thread
//! (OD-THR152 A). No tool answers a request, reads the content of a session or continues a
//! session: an answer is a trust decision, content can hold a secret, and only a person continues
//! a session (OD-THR149 A). The hub refuses those to an API key and to a declared agent as well.
//! A start of an agent needs "takes work" on the node (OD-THR150 A); a start on the hub waits for
//! task TH210 (OD-THR151 A), so the tool names a node, or lets the hub pick the machine with
//! `any_device` (THR-291). The tool never accepts the load of the hub (`hubLoad`): on a small hub,
//! a pick of the hub is refused, and the operator starts it with `anima code sessions start`.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{ProgramName, program_word};
use crate::agents::remote_threads;
use crate::agents::session_changes::{self, StartAsk};
use crate::hub::Hub;
use crate::mcp::arguments::{object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::mcp::untrusted::{cleaned, fitted};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionTool {
    Import,
    Forget,
    Start,
    Prompt,
    Stop,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReferenceInput {
    /// The ID of the session, as `anima_code_sessions` gives it.
    session: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StartInput {
    /// The ID or exact name of the node that runs the session; leave it out with `any_device`.
    #[serde(default)]
    node: Option<String>,
    /// `true`: the hub picks the machine with the least load that can take the session, in its
    /// folder of the project (THR-291). Give it or `node`, not both.
    #[serde(default)]
    any_device: bool,
    /// `claude_code` or `codex`.
    program: ProgramName,
    /// The repository of the project, `host/owner/name`.
    project: String,
    /// The first prompt, at most 64 KiB.
    prompt: String,
    /// `full_access` (the default), `accept_edits`, `ask` or `plan`.
    #[serde(default)]
    access: Option<String>,
    /// The ID of an account of `anima_code_accounts`, for a session that runs on the hub; left out,
    /// the default of the program. Only with `any_device`.
    #[serde(default)]
    account: Option<String>,
    /// A UUID for this start. Give the `launch` of an earlier answer to retry it without a
    /// second session; left out, the tool makes a new one.
    #[serde(default)]
    launch: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PromptInput {
    /// The ID of the thread, as `anima_agents_threads` on a device gives it.
    thread: String,
    /// The prompt, at most 64 KiB.
    prompt: String,
    /// A UUID for this prompt. Give the `command` of an earlier answer to retry it; left out,
    /// the tool makes a new one.
    #[serde(default)]
    command: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StopInput {
    /// The ID of the thread.
    thread: String,
    /// `true` ends the process of the thread; `false` (the default) interrupts the turn that
    /// runs now.
    #[serde(default)]
    end: bool,
    /// A UUID for this stop. Give the `command` of an earlier answer to retry it.
    #[serde(default)]
    command: Option<String>,
}

impl SessionTool {
    pub(super) fn definition(self) -> Definition {
        match self {
            Self::Import => Definition::new::<ReferenceInput>(
                "anima_code_session_import",
                Access::Write,
                Effect::Sets,
                "Puts one session of `anima_code_sessions` into the inbox of Code. The hub keeps \
                 the reference after the node no longer lists it. It reads no content. Returns \
                 the reference.",
            )
            .returns(&[(
                "session",
                "object",
                "id, node, program, project, title, imported.",
            )]),
            Self::Forget => Definition::new::<ReferenceInput>(
                "anima_code_session_forget",
                Access::Write,
                Effect::Removes,
                "Takes one session out of the inbox of Code. The session on its node does not \
                 change. Returns whether it was in the inbox.",
            )
            .returns(&[(
                "removed",
                "boolean",
                "True when the session was in the inbox.",
            )]),
            Self::Start => Definition::new::<StartInput>(
                "anima_code_session_start",
                Access::Write,
                Effect::Adds,
                "Starts a new session of Claude Code or Codex on a node, in the one folder that \
                 the node offers for the project, with the first prompt. The node must take \
                 work. With `any_device` in place of `node`, the hub picks the machine with the \
                 least load that can take it. It cannot continue a session. Returns the \
                 receipt; give its `launch` again to retry.",
            )
            .returns(&[(
                "start",
                "object",
                "launch, state, cause, thread, binding, firstCommand.",
            )]),
            Self::Prompt => Definition::new::<PromptInput>(
                "anima_code_thread_prompt",
                Access::Write,
                Effect::Acts,
                "Sends a prompt to a thread on a node. It does not answer a question or an \
                 approval of the thread. Returns the receipt; give its `command` again to retry.",
            )
            .returns(&[("command", "object", "command, state, cause.")]),
            Self::Stop => Definition::new::<StopInput>(
                "anima_code_thread_stop",
                Access::Write,
                Effect::Removes,
                "Interrupts the turn that a thread runs now, or ends its process with `end`. It \
                 needs no process ID: the hub stops what the thread runs. Work that the turn did \
                 not finish is lost. Use it only when the operator asked. \
                 Returns the receipt.",
            )
            .returns(&[("command", "object", "command, state, cause.")]),
        }
    }

    pub(super) async fn call(
        self,
        hub: &Hub,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        let (key, value) = match self {
            Self::Import => {
                let input: ReferenceInput = parse(arguments)?;
                let row = session_changes::import(hub, input.session).await?;
                let row = json!({
                    "id": row.id, "node": row.device_id, "program": row.program,
                    "project": row.repository, "title": row.title, "imported": row.imported_at,
                });
                ("session", row)
            }
            Self::Forget => {
                let input: ReferenceInput = parse(arguments)?;
                let removed = session_changes::forget(hub, input.session).await?;
                ("removed", Value::Bool(removed))
            }
            Self::Start => ("start", start(hub, parse(arguments)?).await?),
            Self::Prompt => {
                let input: PromptInput = parse(arguments)?;
                let command = input.command.unwrap_or_else(new_id);
                let receipt =
                    remote_threads::prompt(hub, command, input.thread, input.prompt).await?;
                ("command", receipt)
            }
            Self::Stop => {
                let input: StopInput = parse(arguments)?;
                let command = input.command.unwrap_or_else(new_id);
                let receipt = remote_threads::stop(hub, command, input.thread, input.end).await?;
                ("command", receipt)
            }
        };
        Ok(Value::Object(fitted(object([(key, cleaned(value))]))))
    }
}

async fn start(hub: &Hub, input: StartInput) -> Result<Value, ToolError> {
    if input.node.is_some() == input.any_device {
        return Err(ToolError::Refused(
            "Give `node` or `any_device`, one of the two.".to_owned(),
        ));
    }
    let ask = StartAsk {
        account: input.account,
        launch: input.launch.unwrap_or_else(new_id),
        node: input.node,
        any_device: input.any_device,
        claude_code: program_word(input.program) == "claude_code",
        project: input.project,
        folder: None,
        access: input.access,
        prompt: input.prompt,
        continues: None,
        hub_options: session_changes::HubOptions::default(),
    };
    let receipt = session_changes::start(hub, ask).await?;
    Ok(remote_threads::encoded(&receipt)?)
}

fn new_id() -> String {
    remote_threads::new_command()
}
