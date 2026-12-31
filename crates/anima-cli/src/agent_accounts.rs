//! `anima code account`: the accounts of agent programs that the hub holds for its bots and sessions
//! (THR-341 to THR-349, task TH255, CMD-030). The read takes any token. A person renames an account or
//! sets the default. The removal is for the person in the Anima app or a browser only (R-771): its
//! command says so and sends nothing. The MCP tool `anima_code_accounts` only reads.
//! No command takes or prints a sign-in or a key (MCP-004, LOG-007).

pub mod documents;

use serde::Serialize;
use serde_json::Value;

use self::documents::{
    AgentAccountDefault, AgentAccountList, AgentAccountRename, agent_account_default,
    agent_account_list, agent_account_rename,
};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::{Cell, Table};

/// One account as the hub reports it.
pub type Account = agent_account_list::AgentAccountListHubAgentAccounts;

#[derive(Debug, clap::Subcommand)]
pub enum AccountCommand {
    /// List the accounts of the hub: the state of each, and the bots that use it.
    List(ListArgs),
    /// Give an account a different label.
    Rename(RenameArgs),
    /// Make an account the default of its program: each bot that names no account uses it.
    Default(DefaultArgs),
    /// Delete an account: only the Anima app or a browser does it.
    Remove(RemoveArgs),
}

impl AccountCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown account, a refusal, a missing token, or the command that only the
    /// Anima app or a browser runs.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Rename(args) => args.run(invocation).await,
            Self::Default(args) => args.run(invocation).await,
            Self::Remove(_) => Err(Failure::Forbidden {
                message: "Only the person in the Anima app or a browser can delete an account of \
                          the hub: the hub refuses the token of the command line for it."
                    .to_owned(),
                hint: Some(Hint::say("Open Integrations in the Anima app.")),
            }),
        }
    }
}

/// Reads the accounts, of `program` only when it is set.
///
/// # Errors
/// The hub's refusal or a fault of the network.
pub async fn read(hub: &Hub, program: Option<String>) -> Result<Vec<Account>, Failure> {
    let variables = agent_account_list::Variables { program };
    Ok(hub
        .run::<AgentAccountList>(variables)
        .await?
        .hub_agent_accounts)
}

/// The ID of the account that `text` names by its ID or its label, of `program` only when it is set.
///
/// # Errors
/// [`Failure::NotFound`] when no account has it; [`Failure::Usage`] when accounts of two programs have
/// this label.
pub async fn resolve(hub: &Hub, program: Option<&str>, text: &str) -> Result<String, Failure> {
    let accounts = read(hub, program.map(str::to_owned)).await?;
    if let Some(account) = accounts.iter().find(|account| account.id == text) {
        return Ok(account.id.clone());
    }
    let mut named = accounts.iter().filter(|account| account.label == text);
    match (named.next(), named.next()) {
        (Some(account), None) => Ok(account.id.clone()),
        (Some(_), Some(_)) => Err(Failure::Usage {
            message: "Accounts of two programs have this label. Give the ID.".to_owned(),
            hint: Some(Hint::run("anima code account list")),
        }),
        (None, _) => Err(Failure::NotFound {
            message: "No account of the hub has this ID or label.".to_owned(),
            hint: Some(Hint::run("anima code account list")),
        }),
    }
}

#[derive(Debug, clap::Args)]
pub struct ListArgs {
    /// Only this agent program, such as `codex`.
    #[arg(long)]
    program: Option<String>,
}

impl ListArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let accounts = read(&invocation.hub()?, self.program).await?;
        invocation
            .output
            .data(&accounts, |accounts| table(accounts))
    }
}

#[derive(Debug, clap::Args)]
pub struct RenameArgs {
    /// The account's ID or label.
    account: String,
    /// The new label: 1 to 40 characters.
    label: String,
}

impl RenameArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, None, &self.account).await?;
        let variables = agent_account_rename::Variables {
            id,
            label: self.label,
        };
        let answer = hub.run::<AgentAccountRename>(variables).await?;
        let renamed = answer.rename_hub_agent_account;
        invocation.output.data(&renamed, record)
    }
}

#[derive(Debug, clap::Args)]
pub struct DefaultArgs {
    /// The account's ID or label.
    account: String,
}

impl DefaultArgs {
    /// Sets the default after a question (tier confirm, UI-033): bots change their account by it.
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, None, &self.account).await?;
        invocation.prompter.confirm(&format!(
            "Make {} the default account? Each bot on the hub of this program that names no \
             account uses it from its next run.",
            self.account
        ))?;
        let variables = agent_account_default::Variables { id };
        let answer = hub.run::<AgentAccountDefault>(variables).await?;
        let account = answer.set_default_hub_agent_account;
        invocation.output.data(&account, record)
    }
}

#[derive(Debug, clap::Args)]
pub struct RemoveArgs {
    /// Not used: the command only says where to delete an account.
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _given: Vec<String>,
}

fn text(value: &Value) -> String {
    match value {
        Value::Null => "-".to_owned(),
        Value::String(text) => text.clone(),
        Value::Array(names) if names.is_empty() => "-".to_owned(),
        Value::Array(names) => names.iter().map(text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// `WORKING`, or `NEEDS_SIGN_IN (REFUSED)`.
fn state(account: &Value) -> String {
    match &account["failure"] {
        Value::Null => text(&account["state"]),
        failure => format!("{} ({})", text(&account["state"]), text(failure)),
    }
}

fn table(accounts: &[Account]) -> Table {
    let mut table = Table::new(vec![
        "PROGRAM", "LABEL", "DEFAULT", "STATE", "KIND", "BOTS", "ID",
    ]);
    for account in accounts {
        let account = serde_json::to_value(account).unwrap_or_default();
        let default = if account["isDefault"] == Value::Bool(true) {
            "yes"
        } else {
            "-"
        };
        table.row(vec![
            Cell::new(&text(&account["program"])),
            Cell::new(&text(&account["label"])),
            Cell::new(default),
            Cell::new(&state(&account)),
            Cell::new(&text(&account["kind"])),
            Cell::new(&text(&account["bots"])),
            Cell::new(&text(&account["id"])),
        ]);
    }
    table
}

fn record<T: Serialize>(account: &T) -> Table {
    let account = serde_json::to_value(account).unwrap_or_default();
    let mut table = Table::record();
    table.pair("Label", text(&account["label"]));
    table.pair("ID", text(&account["id"]));
    table.pair("Program", text(&account["program"]));
    table.pair("Default", text(&account["isDefault"]));
    table.pair("State", state(&account));
    table.pair("Bots", text(&account["bots"]));
    table
}
