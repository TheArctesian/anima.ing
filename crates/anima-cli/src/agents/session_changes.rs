//! `anima code sessions import`, `forget` and `start` (TH211, Section 6.16.1, R-770): the
//! import is a mark on one reference that the hub keeps (OD-THR148 A); a start runs on a node
//! through the hub (R-458). A write token may import, forget and start a new session; only a
//! person login continues one (OD-THR149 A). A start on the hub runs on the runner of the hub
//! (TH210).

use std::io::Read as _;

use graphql_client::GraphQLQuery;

use crate::{
    agent_accounts::resolve as resolve_account,
    devices::get::resolve,
    failure::{Failure, Hint},
    hub::{Hub, scalars::DateTime, token::TokenKind},
    invocation::Invocation,
    output::Table,
};

macro_rules! documents {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(GraphQLQuery)]
        #[graphql(
            schema_path = "schema.graphql",
            query_path = "src/agents/session_changes.graphql",
            response_derives = "Serialize, Debug",
            skip_serializing_none
        )]
        struct $name;
    )+};
}

documents!(HubSessionImport, HubSessionForget, HubSessionStart);

/// The reference that an import gives back.
pub(crate) type Imported = hub_session_import::HubSessionImportImportAgentSession;
/// The receipt of a start, as `startAgentThread` gives it.
pub(crate) type Receipt = hub_session_start::HubSessionStartStartAgentSession;

/// The largest first prompt that the hub takes (K10 Section 6.5 D).
const PROMPT_LIMIT: u64 = 64 * 1024;

/// Puts the session of `reference` into the inbox of Code.
///
/// # Errors
/// The hub's refusal: `NOT_FOUND` for an unknown reference, `FORBIDDEN` for a READ key.
pub(crate) async fn import(hub: &Hub, reference: String) -> Result<Imported, Failure> {
    Ok(hub
        .run::<HubSessionImport>(hub_session_import::Variables { reference })
        .await?
        .import_agent_session)
}

/// Takes the session of `reference` out of the inbox of Code; false when it was not in it.
///
/// # Errors
/// The hub's refusal.
pub(crate) async fn forget(hub: &Hub, reference: String) -> Result<bool, Failure> {
    Ok(hub
        .run::<HubSessionForget>(hub_session_forget::Variables { reference })
        .await?
        .remove_agent_session_import)
}

/// What a start asks, as the command and the MCP tool give it.
#[derive(Debug)]
pub(crate) struct StartAsk {
    /// A UUID made once for this start; a retry gives the same one.
    pub launch: String,
    /// A device's ID or exact name; `None` for the hub, or for any device.
    pub node: Option<String>,
    /// The hub picks the machine (THR-291); `node` and `folder` are then `None`.
    pub any_device: bool,
    /// `true` for Claude Code, `false` for Codex.
    pub claude_code: bool,
    /// The repository of the project, `host/owner/name`.
    pub project: String,
    pub folder: Option<String>,
    pub access: Option<String>,
    pub prompt: String,
    /// The ID of an account of the hub (THR-342); `None` for the default of the program.
    pub account: Option<String>,
    /// An imported reference to continue; a person login only.
    pub continues: Option<String>,
    pub hub_options: HubOptions,
}

/// Starts a session as `ask` says.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown node; the hub's refusal.
pub(crate) async fn start(hub: &Hub, ask: StartAsk) -> Result<Receipt, Failure> {
    let device = match ask.node.as_deref() {
        Some(node) => Some(resolve(hub, node).await?),
        None => None,
    };
    let program = if ask.claude_code {
        hub_session_start::AgentThreadLaunchProgram::claude_code
    } else {
        hub_session_start::AgentThreadLaunchProgram::codex
    };
    let input = hub_session_start::AgentSessionStartInput {
        launch: ask.launch,
        device,
        any_device: ask.any_device,
        program,
        project: ask.project,
        folder: ask.folder,
        access: ask.access,
        prompt: ask.prompt,
        local_model: ask.hub_options.local_model,
        continues: ask.continues,
        account: ask.account,
        hub_load: ask.hub_options.hub_load,
        persist_workspace: ask.hub_options.persist_workspace.then_some(true),
    };
    Ok(hub
        .run::<HubSessionStart>(hub_session_start::Variables { input })
        .await?
        .start_agent_session)
}

#[derive(Debug, clap::Args)]
pub struct ImportArgs {
    /// The ID of the reference, as `list` gives it.
    id: String,
}

impl ImportArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let imported = import(&invocation.hub()?, self.id).await?;
        invocation.output.data(&imported, |row| {
            let mut table = Table::record();
            table.pair("ID", row.id.as_str());
            table.pair("Node", row.device_id.as_str());
            table.pair("Program", row.program.as_str());
            table.pair("Project", row.repository.as_deref().unwrap_or("none"));
            table.pair("Title", row.title.as_str());
            table.pair("Imported", row.imported_at.clone().unwrap_or_default());
            table
        })?;
        invocation.output.note(&format!(
            "The session is in the inbox of Code. Read it with `anima code sessions show {}`.",
            imported.id
        ));
        Ok(())
    }
}

#[derive(Debug, clap::Args)]
pub struct ForgetArgs {
    /// The ID of the reference, as `list --imported` gives it.
    id: String,
}

impl ForgetArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let was_imported = forget(&invocation.hub()?, self.id).await?;
        invocation.output.note(if was_imported {
            "The session is out of the inbox of Code. It does not change on its node."
        } else {
            "The session was not in the inbox of Code."
        });
        Ok(())
    }
}

#[derive(Debug, clap::Args)]
#[command(group = clap::ArgGroup::new("place").required(true).args(["on", "on_hub", "any_device"]))]
pub struct StartArgs {
    /// The node: a device name or ID.
    #[arg(long)]
    on: Option<String>,
    /// Start on the runner of the hub; give --hub-load too.
    #[arg(long)]
    on_hub: bool,
    /// The hub picks the machine with the least load that can take the session (THR-291); give
    /// --hub-load too, as the pick may be the hub.
    #[arg(long, conflicts_with = "folder")]
    any_device: bool,
    /// `claude_code` or `codex`.
    #[arg(long, value_parser = ["claude_code", "codex"])]
    program: String,
    /// The repository of the project, `host/owner/name`.
    #[arg(long)]
    project: String,
    /// The folder on the node; left out, the hub takes the one folder that the node offers.
    #[arg(long)]
    folder: Option<String>,
    /// `full_access` (the default), `accept_edits`, `ask` or `plan`.
    #[arg(long)]
    access: Option<String>,
    /// The first prompt; left out, it is read from standard input.
    #[arg(long)]
    prompt: Option<String>,
    /// Continue an imported session by its reference ID (a person login only).
    #[arg(long = "continue")]
    continues: Option<String>,
    /// The launch ID of an earlier try, to retry it without a second start.
    #[arg(long)]
    launch: Option<String>,
    /// The account of the hub that a session on the hub uses, by ID or label; left out, the default
    /// of the program. A computer uses its own sign-in.
    #[arg(long, conflicts_with = "on")]
    account: Option<String>,
    #[command(flatten)]
    hub_options: HubOptions,
}

/// Only a person at the CLI can opt in. The MCP tool uses the defaults.
#[derive(Debug, Default, clap::Args)]
pub(crate) struct HubOptions {
    /// Resume with the same local model, e.g. @ollama/demo:7b, in Ask mode.
    #[arg(long, requires_all = ["continues", "on"])]
    local_model: Option<String>,
    /// Accept that a session on the hub uses its processor and memory.
    #[arg(long)]
    hub_load: bool,
    /// Keep this checkout across supervised hub sessions (person login, --access ask).
    #[arg(long, requires = "on_hub", conflicts_with_all = ["folder", "continues"])]
    persist_workspace: bool,
}

impl HubOptions {
    fn access(&self, given: Option<String>) -> Result<Option<String>, Failure> {
        let mode = if self.local_model.is_some() {
            "local_ask"
        } else if self.persist_workspace {
            "ask"
        } else {
            return Ok(given);
        };
        if given.as_deref().is_some_and(|value| value != "ask") {
            return Err(Failure::Input {
                what: "access".to_owned(),
                reason: "saved workspaces and local resumes require --access ask".to_owned(),
            });
        }
        Ok(Some(mode.to_owned()))
    }
}

impl StartArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if self.continues.is_some()
            && hub
                .token()
                .is_some_and(|token| token.kind() == TokenKind::ApiKey)
        {
            return Err(Failure::Forbidden {
                message: "Only a person login continues a session. Start a new one instead."
                    .to_owned(),
                hint: Some(Hint::run("anima auth login")),
            });
        }
        let access = self.hub_options.access(self.access)?;
        let prompt = match self.prompt {
            Some(prompt) => prompt,
            None => read_prompt()?,
        };
        let account = match &self.account {
            Some(account) => Some(resolve_account(&hub, Some(&self.program), account).await?),
            None => None,
        };
        let ask = StartAsk {
            account,
            launch: self
                .launch
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            node: self.on,
            any_device: self.any_device,
            claude_code: self.program == "claude_code",
            project: self.project,
            folder: self.folder,
            access,
            hub_options: self.hub_options,
            prompt,
            continues: self.continues,
        };
        let receipt = start(&hub, ask).await?;
        invocation.output.data(&receipt, |receipt| {
            let mut table = Table::record();
            table.pair("Launch", receipt.launch.as_str());
            table.pair("State", format!("{:?}", receipt.state));
            table.pair("First command", receipt.first_command.as_str());
            table
        })?;
        invocation.output.note(&format!(
            "To retry this start without a second session, give `--launch {}`.",
            receipt.launch
        ));
        Ok(())
    }
}

/// The prompt from standard input, at most 64 KiB.
fn read_prompt() -> Result<String, Failure> {
    let refused = || Failure::Input {
        what: "first prompt".to_owned(),
        reason: "give --prompt or at most 64 KiB of text on standard input".to_owned(),
    };
    let mut prompt = String::new();
    let length = std::io::stdin()
        .lock()
        .take(PROMPT_LIMIT + 1)
        .read_to_string(&mut prompt)
        .map_err(|_| refused())?;
    if u64::try_from(length).map_or(true, |length| length > PROMPT_LIMIT)
        || prompt.trim().is_empty()
    {
        return Err(refused());
    }
    Ok(prompt)
}
