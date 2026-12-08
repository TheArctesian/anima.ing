use graphql_client::GraphQLQuery;

use crate::{
    devices::get::resolve,
    failure::Failure,
    hub::{
        Hub,
        scalars::{DateTime, JSON},
        subscription::Subscription,
    },
    invocation::Invocation,
    output::{
        Cell, Table,
        stream::{self, Reader},
    },
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_threads.graphql",
    response_derives = "Serialize"
)]
struct HubThreads;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_threads.graphql",
    response_derives = "Serialize"
)]
struct HubThread;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_threads.graphql",
    response_derives = "Serialize"
)]
struct WatchHubThread;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_threads.graphql",
    response_derives = "Serialize"
)]
struct HubSessionReferences;

/// `anima agents hub-sessions`: the references to the sessions the nodes reported (THR-287).
#[derive(Debug, clap::Args)]
pub struct SessionReferencesArgs {
    /// Only the sessions of this device (name or ID).
    #[arg(long)]
    device: Option<String>,
    /// Only the sessions of this program: `claude_code` or `codex`.
    #[arg(long)]
    program: Option<String>,
    /// Only the sessions of this repository.
    #[arg(long)]
    project: Option<String>,
    /// The most references to show, the last active first (1 to 200).
    #[arg(long, default_value_t = 50)]
    first: i64,
    /// The cursor of the page before.
    #[arg(long)]
    after: Option<String>,
}

/// One summary of a thread on the hub, as `anima agents threads --device` lists it.
pub(crate) type HubThreadRow = hub_threads::HubThreadsAgentThreadsNodes;

#[derive(Debug, clap::Args)]
pub struct ReadArgs {
    id: String,
}

#[derive(Debug, clap::Args)]
pub struct WatchArgs {
    id: String,
    #[arg(long, default_value = "0")]
    after: String,
}

pub(crate) async fn list(
    hub: &Hub,
    (device, program): (Option<&str>, Option<&str>),
    first: i64,
    after: Option<String>,
) -> Result<hub_threads::HubThreadsAgentThreads, Failure> {
    let device = match device {
        Some(name) => Some(resolve(hub, name).await?),
        None => None,
    };
    Ok(hub
        .run::<HubThreads>(hub_threads::Variables {
            device,
            program: program.map(str::to_owned),
            first,
            after,
        })
        .await?
        .agent_threads)
}

pub(crate) fn list_table(page: &hub_threads::HubThreadsAgentThreads) -> Table {
    let mut table = Table::new(vec![
        "ID", "DEVICE", "PROGRAM", "STATE", "TITLE", "QUESTION",
    ]);
    for row in &page.nodes {
        let question = row.question.as_ref().map_or_else(String::new, |asked| {
            question_line(&asked.text, &asked.choices)
        });
        table.row(vec![
            Cell::new(&row.id),
            Cell::new(&row.device_id),
            Cell::new(&row.program),
            Cell::new(&row.state),
            Cell::new(&row.title),
            Cell::new(&question),
        ]);
    }
    table
}

/// The open question of a thread on one line: its text, then its choices (TH185). The person
/// answers it in the client or with `anima agents remote answer`; no command here answers.
pub(crate) fn question_line(text: &str, choices: &[String]) -> String {
    if choices.is_empty() {
        return text.to_owned();
    }
    format!("{text} ({})", choices.join(" | "))
}

impl ReadArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let snapshot = hub
            .run::<HubThread>(hub_thread::Variables { id: self.id })
            .await?;
        invocation.output.data(&snapshot.agent_thread, |snapshot| {
            let mut table = Table::new(vec!["SEQUENCE", "ENTRY"]);
            if let Some(snapshot) = snapshot {
                if let Some(asked) = &snapshot.summary.question {
                    let line = question_line(&asked.text, &asked.choices);
                    table.row(vec![Cell::new("question"), Cell::new(&line)]);
                }
                for entry in &snapshot.entries {
                    table.row(vec![
                        Cell::new(&entry.sequence),
                        Cell::new(&entry.content.to_string()),
                    ]);
                }
            }
            table
        })
    }
}

impl WatchArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let variables = watch_hub_thread::Variables {
            id: self.id,
            after: self.after,
        };
        let mut updates = Subscription::open::<WatchHubThread>(&hub, variables).await?;
        while let Some(update) = updates.next().await {
            let entry = update?.agent_thread_entries;
            if stream::emit(invocation.output.json(), &entry, |entry| {
                format!("{}  {}", entry.sequence, entry.content)
            })? == Reader::Gone
            {
                break;
            }
        }
        Ok(())
    }
}

impl SessionReferencesArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device = match self.device.as_deref() {
            Some(name) => Some(resolve(&hub, name).await?),
            None => None,
        };
        let variables = hub_session_references::Variables {
            device,
            program: self.program,
            project: self.project,
            first: self.first,
            after: self.after,
        };
        let page = hub
            .run::<HubSessionReferences>(variables)
            .await?
            .agent_session_references;
        invocation.output.data(&page, |page| {
            let mut table = Table::new(vec!["ID", "DEVICE", "PROGRAM", "TITLE", "ACTIVITY"]);
            for row in &page.nodes {
                table.row(vec![
                    Cell::new(&row.id),
                    Cell::new(&row.device_id),
                    Cell::new(&row.program),
                    Cell::new(&row.title),
                    Cell::new(&row.activity_at),
                ]);
            }
            table
        })
    }
}
