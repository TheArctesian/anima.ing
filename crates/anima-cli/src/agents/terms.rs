//! `anima code terms`: the one-time terms confirmation of an agent program on a device (BOT-038,
//! THR-233 to THR-235, R-737). A start that the hub admits waits for it. Only a person login
//! answers; there is no MCP tool, because the answer is a trust decision (MCP-005).

use clap::ValueEnum;
use graphql_client::GraphQLQuery;

use crate::{
    devices::get::resolve,
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::{Cell, Table},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/terms.graphql",
    response_derives = "Serialize, Debug, PartialEq, Clone",
    skip_serializing_none
)]
struct AgentTermsList;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/terms.graphql",
    response_derives = "Serialize, Debug",
    skip_serializing_none
)]
struct AgentTermsAnswered;

use agent_terms_answered::{AgentTermsAnswer as Answer, AgentTermsInput};
use agent_terms_list::{AgentTermsListAgentTerms as Terms, AgentTermsProgram};

#[derive(Debug, clap::Subcommand)]
pub enum TermsCommand {
    /// Show the vendor terms of each agent on a device, and whether you confirmed them there.
    List(PlaceArgs),
    /// Confirm that the sign-in of an agent on a device is your own and that you follow the
    /// terms of its vendor. Threads of that agent start there only after this.
    Confirm(AnswerArgs),
    /// Take a confirmation back: no new thread of that agent starts on the device. A thread that
    /// runs continues.
    Withdraw(AnswerArgs),
}

#[derive(Debug, clap::Args)]
pub struct PlaceArgs {
    /// The device's ID or exact name; without it, the hub itself.
    #[arg(long)]
    on: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct AnswerArgs {
    #[arg(value_enum)]
    agent: Agent,
    #[command(flatten)]
    place: PlaceArgs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Agent {
    ClaudeCode,
    Codex,
    Grok,
    Copilot,
    Opencode,
}

impl Agent {
    const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
            Self::Grok => "Grok",
            Self::Copilot => "GitHub Copilot",
            Self::Opencode => "OpenCode",
        }
    }

    fn is(self, program: &AgentTermsProgram) -> bool {
        matches!(
            (self, program),
            (Self::ClaudeCode, AgentTermsProgram::claude_code)
                | (Self::Codex, AgentTermsProgram::codex)
                | (Self::Grok, AgentTermsProgram::grok)
                | (Self::Copilot, AgentTermsProgram::copilot)
                | (Self::Opencode, AgentTermsProgram::opencode)
        )
    }
}

impl TermsCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; [`Failure::Usage`] when it cannot ask and
    /// `--yes` is not set; the hub's refusal of an API key or an AI agent.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        match self {
            Self::List(place) => {
                let device = place.device(&hub).await?;
                invocation
                    .output
                    .data(&terms(&hub, device).await?, |rows| table(rows))
            }
            Self::Confirm(args) => args.answer(invocation, &hub, Answer::confirm).await,
            Self::Withdraw(args) => args.answer(invocation, &hub, Answer::withdraw).await,
        }
    }
}

impl PlaceArgs {
    async fn device(&self, hub: &Hub) -> Result<Option<String>, Failure> {
        match &self.on {
            Some(device) => Ok(Some(resolve(hub, device).await?)),
            None => Ok(None),
        }
    }
}

impl AnswerArgs {
    async fn answer(
        self,
        invocation: &Invocation,
        hub: &Hub,
        answer: Answer,
    ) -> Result<(), Failure> {
        let device = self.place.device(hub).await?;
        let row = terms(hub, device.clone())
            .await?
            .into_iter()
            .find(|row| self.agent.is(&row.program))
            .ok_or_else(|| Failure::NotFound {
                message: format!("The hub has no terms of {}.", self.agent.name()),
                hint: None,
            })?;
        if matches!(answer, Answer::confirm) {
            let place = self.place.on.as_deref().unwrap_or("the hub");
            invocation
                .prompter
                .confirm(question(self.agent, place, &row).as_str())?;
        }
        let input = AgentTermsInput {
            device,
            program: match self.agent {
                Agent::ClaudeCode => agent_terms_answered::AgentTermsProgram::claude_code,
                Agent::Codex => agent_terms_answered::AgentTermsProgram::codex,
                Agent::Grok => agent_terms_answered::AgentTermsProgram::grok,
                Agent::Copilot => agent_terms_answered::AgentTermsProgram::copilot,
                Agent::Opencode => agent_terms_answered::AgentTermsProgram::opencode,
            },
            revision: row.revision,
            answer,
        };
        let said = hub
            .run::<AgentTermsAnswered>(agent_terms_answered::Variables { input })
            .await?
            .answer_agent_terms;
        invocation.output.data(&said, |said| {
            let mut table = Table::record();
            table.pair("Agent", self.agent.name());
            table.pair("Confirmed", confirmed(said.confirmed_at.as_deref()));
            table
        })
    }
}

async fn terms(hub: &Hub, device: Option<String>) -> Result<Vec<Terms>, Failure> {
    Ok(hub
        .run::<AgentTermsList>(agent_terms_list::Variables { device })
        .await?
        .agent_terms)
}

fn question(agent: Agent, place: &str, row: &Terms) -> String {
    format!(
        "Anima.ing will start {name} on {place} with the account signed in there. Your messages, \
         attached files and what {name} reads there go to {vendor}. Is it your own account that \
         only you use, and will you follow the terms of {vendor} ({url}, checked {checked})?",
        name = agent.name(),
        vendor = row.vendor,
        url = row.url,
        checked = row.checked_on,
    )
}

fn table(rows: &[Terms]) -> Table {
    let mut table = Table::new(vec![
        "AGENT",
        "VENDOR",
        "VERDICT",
        "CHECKED",
        "CONFIRMED",
        "TERMS",
    ]);
    for row in rows {
        table.row(vec![
            Cell::new(&word(&row.program)),
            Cell::new(&row.vendor),
            Cell::new(&word(&row.verdict)),
            Cell::new(&row.checked_on),
            Cell::new(confirmed(row.confirmed_at.as_deref())),
            Cell::new(&row.url),
        ]);
    }
    table
}

/// The word of an enum of K1, as the hub sent it.
fn word(value: &impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn confirmed(at: Option<&str>) -> &str {
    at.unwrap_or("no")
}
