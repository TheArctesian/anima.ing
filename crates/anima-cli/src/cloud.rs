//! Operator account reads shared by the command line and explicitly selected MCP tools, and the
//! servers in the person's own cloud accounts (CVM-030).
mod account;
mod answer;
mod documents;
mod refusal;
mod server;
mod server_tools;
mod several_tools;
mod tools;
use crate::{
    billing::{
        self,
        account::{Account, AccountError},
    },
    failure::Failure,
    hub::cloud::CloudError,
    invocation::Invocation,
    output::Table,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
pub use server_tools::CloudServerTool;
pub use tools::CloudTool;

#[derive(Debug, clap::Args)]
pub struct CloudArgs {
    #[command(subcommand)]
    command: CloudCommand,
}

#[derive(Debug, clap::Subcommand)]
enum CloudCommand {
    #[command(flatten)]
    Read(Read),
    /// Your own cloud accounts, whose credentials your hub keeps.
    Account {
        #[command(subcommand)]
        command: account::AccountCommand,
    },
    /// Servers that Anima makes in your own cloud accounts.
    Server {
        #[command(subcommand)]
        command: server::ServerCommand,
    },
}

#[derive(Debug, clap::Subcommand)]
pub(crate) enum Read {
    /// List current eligible capacity. An offer is not permission to spend.
    Resources(Query),
    /// Read the state of one existing operation by request ID.
    Status(Status),
}

#[derive(Debug, clap::Args, Deserialize, Serialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    #[arg(long)]
    workload: Option<String>,
    /// Filter by managed, byoc or owned.
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    region: Option<String>,
    #[arg(long)]
    arch: Option<String>,
    #[arg(long)]
    capability: Option<String>,
    #[arg(long)]
    min_cpu: Option<u32>,
    #[arg(long)]
    min_memory_mib: Option<u32>,
    #[arg(long)]
    min_disk_gib: Option<u32>,
    /// Recheck one offer with its original revision.
    #[arg(long, requires = "revision")]
    offer: Option<String>,
    #[arg(long, requires = "offer")]
    revision: Option<String>,
}
#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Status {
    /// The 32 lowercase hexadecimal characters from an existing order.
    request: String,
}

fn tag(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
impl Read {
    fn valid(&self) -> bool {
        match self {
            Self::Resources(q) => {
                q.offer.is_some() == q.revision.is_some()
                    && matches!(
                        q.model.as_deref(),
                        None | Some("owned" | "byoc" | "managed")
                    )
                    && [
                        &q.region,
                        &q.arch,
                        &q.workload,
                        &q.capability,
                        &q.offer,
                        &q.revision,
                    ]
                    .into_iter()
                    .flatten()
                    .all(|s| tag(s))
            }
            Self::Status(s) => {
                s.request.len() == 32
                    && s.request
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }
        }
    }
    pub(crate) fn request(&self) -> (&'static str, Value) {
        match self {
            Self::Resources(q) => {
                let mut body = json!(q);
                if let Some(map) = body.as_object_mut() {
                    map.retain(|_, v| !v.is_null());
                }
                ("resources", body)
            }
            Self::Status(s) => (
                "resources/operations",
                json!({"action":"status","request":s.request}),
            ),
        }
    }
    async fn fetch(&self, account: &Account) -> Result<Value, Failure> {
        if !self.valid() {
            return Err(Failure::Usage{message:"Check the Cloud model, filter names, offer and revision pair or 32-character request ID.".into(),hint:None});
        }
        self.settle(account.resources(self).await)
    }
    /// The projection of the answer of the account, or what its refusal means (CMD-021).
    fn settle(&self, result: Result<Value, AccountError>) -> Result<Value, Failure> {
        let refused = |error| refusal::of(self, error);
        answer::project(self, result.map_err(refused)?)
            .ok_or_else(|| refused(CloudError::Unavailable.into()))
    }
}

/// The offers of account discovery for the workload `app`, with the needs of a catalogue entry
/// as filters (HOST-061). A filter of `None` asks nothing of that value.
///
/// # Errors
/// [`Failure`] with no sign-in, or a page that breaks the contract.
pub(crate) async fn application_offers(
    account: &Account,
    min_memory_mib: Option<u32>,
    min_disk_gib: Option<u32>,
    gpu: bool,
) -> Result<Value, Failure> {
    let query = Query {
        workload: Some("app".to_owned()),
        capability: gpu.then(|| "gpu".to_owned()),
        min_memory_mib,
        min_disk_gib,
        ..Query::default()
    };
    Read::Resources(query).fetch(account).await
}

impl CloudArgs {
    pub(crate) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self.command {
            CloudCommand::Read(read) => {
                let data = read.fetch(&billing::account_of(invocation)).await?;
                invocation.output.data(&data, table)
            }
            CloudCommand::Account { command } => command.run(invocation).await,
            CloudCommand::Server { command } => command.run(invocation).await,
        }
    }
}

fn table(data: &Value) -> Table {
    let mut result = Table::record();
    if let Some(rows) = data["offers"].as_array() {
        result.pair("Availability", data["reason"].as_str().unwrap_or_default());
        if let Some(revision) = data["revision"].as_str() {
            result.pair("Revision", revision);
        }
        for row in rows {
            let text = |name: &str| row[name].as_str().unwrap_or_default();
            let price = row["monthly_usd_cents"].as_u64().map_or_else(
                || "price unknown".into(),
                |n| format!("USD {}.{:02}/month estimated", n / 100, n % 100),
            );
            result.pair(
                text("id"),
                format!(
                    "{} · {} · {} · {} CPU · {} MiB · {} GiB · {} · {price}",
                    text("model"),
                    text("region"),
                    text("arch"),
                    row["cpu"],
                    row["memory_mib"],
                    row["disk_gib"],
                    text("stock")
                ),
            );
        }
    } else {
        result.pair("State", data["state"].as_str().unwrap_or_default());
        result.pair("Removal (Unix seconds)", data["remove_at"].to_string());
        result.pair(
            "Settlement",
            data["settlement"].as_str().unwrap_or_default(),
        );
    }
    result
}
