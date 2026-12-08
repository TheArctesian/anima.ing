//! `anima code sessions list`, `show` and `import`: the agent sessions of every node of the hub
//! (THR-286 to THR-289, TH201).
//!
//! The hub keeps references only. `list` and `import` read references, for a login or an API key.
//! `show` reads the content through the hub from the node that has it, for a person login only
//! (THR-029, THR-288). No MCP tool calls `show`: see `mcp::tools::agents`.

use graphql_client::GraphQLQuery;

use crate::{
    devices::get::resolve,
    failure::{Failure, Hint},
    hub::{
        Hub,
        scalars::{DateTime, JSON},
        token::TokenKind,
    },
    invocation::Invocation,
    output::{Cell, Table},
    paging::MAX_PAGE,
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_sessions.graphql",
    response_derives = "Serialize"
)]
struct HubSessionReferences;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_sessions.graphql",
    response_derives = "Serialize"
)]
struct HubSessionContent;

/// One page of references, as the hub gives it.
pub(crate) type ReferencePage = hub_session_references::HubSessionReferencesAgentSessionReferences;
/// One reference to a session on a node.
pub(crate) type Reference = hub_session_references::HubSessionReferencesAgentSessionReferencesNodes;

/// What a list of references asks, as the command and the MCP tool give it.
#[derive(Debug)]
pub(crate) struct ReferenceAsk {
    /// A device's ID or its exact name.
    pub device: Option<String>,
    /// `claude_code` or `codex`.
    pub program: Option<String>,
    /// The repository the session worked in.
    pub project: Option<String>,
    /// 1 to 200.
    pub first: i64,
    pub after: Option<String>,
}

/// The page of references for `ask`, the last active first.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub(crate) async fn references(hub: &Hub, ask: ReferenceAsk) -> Result<ReferencePage, Failure> {
    let device = match ask.device.as_deref() {
        Some(name) => Some(resolve(hub, name).await?),
        None => None,
    };
    let variables = hub_session_references::Variables {
        device,
        program: ask.program,
        project: ask.project,
        first: ask.first.clamp(1, MAX_PAGE),
        after: ask.after,
    };
    Ok(hub
        .run::<HubSessionReferences>(variables)
        .await?
        .agent_session_references)
}

#[derive(Debug, clap::Subcommand)]
pub enum SessionsCommand {
    /// List the references to the sessions of Claude Code and Codex that the nodes reported to
    /// the hub, the last active first. The hub holds no content of a session.
    List(ListArgs),
    /// Read the content of one session from the node that has it, through the hub (login only).
    Show(ShowArgs),
    /// Show the reference of one session and how to open it in Code. The hub has no import
    /// step: each reference of the index is already a thread of Code (THR-286).
    Import(ImportArgs),
}

impl SessionsCommand {
    /// # Errors
    /// [`Failure`] for an unknown device or session, or a hub refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Show(args) => args.run(invocation).await,
            Self::Import(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct ListArgs {
    /// Only the sessions of this node: a device name or ID.
    #[arg(long, alias = "device")]
    node: Option<String>,
    /// Only the sessions of this program: `claude_code` or `codex`.
    #[arg(long)]
    program: Option<String>,
    /// Only the sessions of this repository.
    #[arg(long)]
    project: Option<String>,
    /// The most references to show (1 to 200).
    #[arg(long, default_value_t = 50, value_parser = clap::value_parser!(i64).range(1..=200))]
    first: i64,
    /// The cursor that the last page gave.
    #[arg(long)]
    after: Option<String>,
}

impl ListArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let ask = ReferenceAsk {
            device: self.node,
            program: self.program,
            project: self.project,
            first: self.first,
            after: self.after,
        };
        let page = references(&invocation.hub()?, ask).await?;
        invocation.output.data(&page, reference_table)?;
        if let Some(cursor) = page
            .page_info
            .end_cursor
            .as_ref()
            .filter(|_| page.page_info.has_next_page)
        {
            invocation
                .output
                .note(&format!("More sessions: add `--after {cursor}`."));
        }
        Ok(())
    }
}

fn reference_table(page: &ReferencePage) -> Table {
    let mut table = Table::new(vec![
        "ID", "NODE", "PROGRAM", "PROJECT", "TITLE", "ACTIVITY",
    ]);
    for row in &page.nodes {
        table.row(vec![
            Cell::new(&row.id),
            Cell::new(&row.device_id),
            Cell::new(&row.program),
            Cell::new(row.repository.as_deref().unwrap_or_default()),
            Cell::new(&row.title),
            Cell::new(&row.activity_at),
        ]);
    }
    table
}

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The ID of the reference, as `list` gives it.
    id: String,
    /// The cursor that the last read gave, to read the entries after it.
    #[arg(long)]
    after: Option<String>,
}

impl ShowArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        refuse_api_key(&hub)?;
        let variables = hub_session_content::Variables {
            id: self.id.clone(),
            after: self.after,
        };
        let content = hub
            .run::<HubSessionContent>(variables)
            .await?
            .agent_session_content
            .ok_or_else(|| not_found(&self.id))?;
        invocation.output.data(&content, content_table)?;
        if let Some(line) = state_line(&content) {
            invocation.output.note(&line);
        }
        Ok(())
    }
}

/// The content of a session is for a person (THR-029): say so before the hub has to.
fn refuse_api_key(hub: &Hub) -> Result<(), Failure> {
    if hub
        .token()
        .is_some_and(|token| token.kind() == TokenKind::ApiKey)
    {
        return Err(Failure::Forbidden {
            message: "The content of a session is for a person login, not an API key.".to_owned(),
            hint: Some(Hint::run("anima auth login")),
        });
    }
    Ok(())
}

type Content = hub_session_content::HubSessionContentAgentSessionContent;
type ReadState = hub_session_content::AgentSessionReadState;

fn content_table(content: &Content) -> Table {
    let mut table = Table::new(vec!["SEQUENCE", "ENTRY"]);
    for entry in &content.entries {
        table.row(vec![
            Cell::new(&entry.sequence),
            Cell::new(&entry.content.to_string()),
        ]);
    }
    table
}

/// Why a read has no entries, or that it has more (THR-288).
fn state_line(content: &Content) -> Option<String> {
    let node = &content.reference.device_id;
    match &content.state {
        ReadState::READ if content.more => {
            let last = content.entries.last().map_or("", |entry| &entry.sequence);
            Some(format!("More entries: add `--after {last}`."))
        }
        ReadState::READ => None,
        ReadState::NODE_DOWN => Some(format!("On {node}, which is down: no content is shown.")),
        ReadState::GONE => Some(format!("The node {node} no longer has this session.")),
        ReadState::NOT_SHARED => Some(format!(
            "Not shared on {node}: transcript sharing is off there, so its content stays on that computer."
        )),
        ReadState::UNAVAILABLE | ReadState::Other(_) => {
            Some("The hub cannot read this session now. Try again later.".to_owned())
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct ImportArgs {
    /// The ID of the reference, as `list` gives it.
    id: String,
}

impl ImportArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let reference = find(&hub, &self.id).await?;
        invocation.output.data(&reference, |reference| {
            let mut table = Table::record();
            table.pair("ID", reference.id.as_str());
            table.pair("Node", reference.device_id.as_str());
            table.pair("Program", reference.program.as_str());
            table.pair("Session in the program", reference.session_id.as_str());
            table.pair("Project", reference.repository.as_deref().unwrap_or("none"));
            table.pair("Title", reference.title.as_str());
            table.pair("Last activity", reference.activity_at.clone());
            table
        })?;
        invocation.output.note(&format!(
            "This session is already a thread of Code. Read it with `anima code sessions show {}`.",
            reference.id
        ));
        Ok(())
    }
}

fn not_found(id: &str) -> Failure {
    Failure::NotFound {
        message: format!("No session has the ID {id}."),
        hint: Some(Hint::run("anima code sessions list")),
    }
}

/// The reference with `id`: the hub has no lookup by ID, so this reads the pages of the index.
async fn find(hub: &Hub, id: &str) -> Result<Reference, Failure> {
    let mut after = None;
    loop {
        let ask = ReferenceAsk {
            device: None,
            program: None,
            project: None,
            first: MAX_PAGE,
            after: after.take(),
        };
        let mut page = references(hub, ask).await?;
        if let Some(found) = page.nodes.drain(..).find(|row| row.id == id) {
            return Ok(found);
        }
        match page.page_info.end_cursor {
            Some(cursor) if page.page_info.has_next_page && after.as_ref() != Some(&cursor) => {
                after = Some(cursor);
            }
            _ => break,
        }
    }
    Err(not_found(id))
}
