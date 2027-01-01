//! `anima code account`: the accounts of agent programs that the hub holds for its bots and sessions
//! (THR-341 to THR-349, task TH255, CMD-030). The read takes any token. A person renames an account or
//! sets the default. A write token starts a test (THR-347, TH256). The removal is for the person in the Anima app or a browser only (R-771): its
//! command says so and sends nothing. The MCP tool `anima_code_accounts` only reads.
//! No command prints a sign-in or a key, and only [`add_key`] takes one, never as an argument (MCP-004, LOG-007).

mod add_key;
pub mod documents;

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use self::documents::{
    AgentAccountDefault, AgentAccountList, AgentAccountRename, AgentAccountTest,
    agent_account_default, agent_account_list, agent_account_rename, agent_account_test,
};
use crate::failure::{Failure, Hint, exit};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::{Cell, Table};

/// One account as the hub reports it.
pub type Account = agent_account_list::AgentAccountListHubAgentAccounts;
/// An account as the start of its test gives it.
pub type Tested = agent_account_test::AgentAccountTestTestHubAgentAccount;

/// A test takes at most 90 seconds, and the runner cleans up after it.
const TEST_READS: u32 = 75;
const TEST_READ_EVERY: Duration = Duration::from_secs(2);

#[derive(Debug, clap::Subcommand)]
pub enum AccountCommand {
    /// List the accounts of the hub: the state of each, and the bots that use it.
    List(ListArgs),
    /// Give the hub an API key of an agent program, from a hidden prompt or standard input.
    AddKey(add_key::AddKeyArgs),
    /// Give an account a different label.
    Rename(RenameArgs),
    /// Start one short run to see if the vendor takes the account. It uses a little of the account.
    Test(TestArgs),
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
            Self::AddKey(args) => args.run(invocation).await,
            Self::Rename(args) => args.run(invocation).await,
            Self::Test(args) => args.run(invocation).await,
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
pub struct TestArgs {
    /// The account's ID or label.
    account: String,
    /// Do not wait for the result: read it later with `anima code account list`.
    #[arg(long)]
    no_wait: bool,
}

impl TestArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, None, &self.account).await?;
        let started = start_test(&hub, id).await?;
        if self.no_wait {
            return invocation.output.data(&started, record);
        }
        let account = finished(&hub, &started.id).await?;
        invocation.output.data(&account, record)?;
        let message = if account.last_worked_at != started.last_worked_at {
            return Ok(());
        } else if account.last_failed_at != started.last_failed_at {
            "The vendor refused the account. Sign in again in the Anima app, or give a new key."
        } else {
            "The test ended with no answer about the account: its state did not change."
        };
        Err(ended(message))
    }
}

/// Starts a test of the account and gives it as it is now.
///
/// # Errors
/// The hub's refusal or a fault of the network.
pub async fn start_test(hub: &Hub, id: String) -> Result<Tested, Failure> {
    let variables = agent_account_test::Variables { id };
    Ok(hub
        .run::<AgentAccountTest>(variables)
        .await?
        .test_hub_agent_account)
}

/// Reads the account until its test ended.
async fn finished(hub: &Hub, id: &str) -> Result<Account, Failure> {
    for _ in 0..TEST_READS {
        tokio::time::sleep(TEST_READ_EVERY).await;
        let accounts = read(hub, None).await?;
        let account = accounts.into_iter().find(|account| account.id == id);
        match account {
            Some(account) if account.testing => {}
            Some(account) => return Ok(account),
            None => {
                return Err(Failure::NotFound {
                    message: "The account was deleted during its test.".to_owned(),
                    hint: None,
                });
            }
        }
    }
    Err(ended("The test still runs."))
}

fn ended(message: &str) -> Failure {
    Failure::Ended {
        message: message.to_owned(),
        status: exit::FAILURE,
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
