//! The copies of the sign-ins of agent programs that the hub keeps for its bots (THR-264).
//! `copy-sign-in` and `sign-in-sources` (task TH207, K8 Section 14, R-770) take a login, browser
//! or command-line token. `sign-ins` and `remove-sign-in` (task TH204) are for the person in the
//! Anima app or a browser only (R-771): they send nothing and say so. None has an MCP tool: they
//! name the place of a secret or move it (MCP-004, THR-281).

use super::definition::choices::ProgramArg;
use super::documents::{
    AgentSignInCopy, AgentSignInSourcesRead, agent_sign_in_copy, agent_sign_in_sources_read,
};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Cell, Table};

type Source = agent_sign_in_sources_read::AgentSignInSourcesReadAgentSignInSources;

#[derive(Debug, clap::Args)]
pub struct CopySignInArgs {
    /// The agent program whose sign-in the hub copies.
    #[arg(long, value_enum)]
    program: ProgramArg,
    /// The node, by ID or name, on which the person is signed in.
    #[arg(long)]
    from: String,
}

impl CopySignInArgs {
    /// Asks the node for its sign-in and keeps the copy on the hub, after a question (tier
    /// confirm, UI-033). It prints the program, the node and the time, never a value.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--yes` is not set; [`Failure::NotFound`] for an
    /// unknown node; the hub's refusal: UNAVAILABLE when the node is down or does not permit a
    /// copy, VALIDATION with the reason of the node.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device = resolve(&hub, &self.from).await?;
        let program = self.program.k1();
        invocation.prompter.confirm(&format!(
            "Copy the sign-in of {program} from {} to the hub? Each bot on the hub with {program} \
             will use it.",
            self.from
        ))?;
        let variables = agent_sign_in_copy::Variables {
            program: program_of(self.program),
            device,
        };
        let copied = hub.run::<AgentSignInCopy>(variables).await?;
        invocation
            .output
            .data(&copied.copy_agent_sign_in_to_hub, |copied| {
                let mut table = Table::record();
                table.pair("Program", program);
                table.pair("Copied from", copied.device_id.as_str());
                table.pair("Copied at", copied.copied_at.as_str());
                table
            })
    }
}

#[derive(Debug, clap::Args)]
pub struct SignInSourcesArgs {
    /// Only this agent program.
    #[arg(long, value_enum)]
    program: Option<ProgramArg>,
}

impl SignInSourcesArgs {
    /// Prints, for each node and program, the sign-in state and whether the hub can copy it.
    ///
    /// # Errors
    /// The hub's refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let variables = agent_sign_in_sources_read::Variables {
            program: self.program.map(sources_program_of),
        };
        let sources = hub
            .run::<AgentSignInSourcesRead>(variables)
            .await?
            .agent_sign_in_sources;
        invocation.output.data(&sources, |sources| table(sources))
    }
}

fn table(sources: &[Source]) -> Table {
    let mut table = Table::new(vec![
        "NODE", "PROGRAM", "SIGN-IN", "COPY", "REPORTED", "NEXT",
    ]);
    for source in sources {
        let program = crate::output::text::enum_name(&source.program);
        table.row(vec![
            Cell::new(&source.device_id),
            Cell::new(&program),
            Cell::new(&crate::output::text::enum_name(&source.state)),
            Cell::new(&crate::output::text::enum_name(&source.copy)),
            Cell::new(&source.reported_at),
            Cell::new(&next(source, &program)),
        ]);
    }
    table
}

/// What the person does next for this source, in the words of the contract.
fn next(source: &Source, program: &str) -> String {
    use agent_sign_in_sources_read::{AgentSignInCopy as Copy, AgentSignInState as State};
    match (&source.copy, &source.state) {
        (Copy::OFF, _) => format!("At that computer, run `anima-daemon sign-ins allow {program}`."),
        (Copy::UNSUPPORTED, _) => "Anima cannot copy it from this node. Name a Linux node.".into(),
        (Copy::PERMITTED, State::SIGNED_IN) => {
            format!(
                "anima code bot copy-sign-in --program {program} --from {}",
                source.device_id
            )
        }
        (Copy::PERMITTED, State::SIGNED_OUT) => format!("Sign in to {program} on that node."),
        _ => "-".to_owned(),
    }
}

const fn program_of(program: ProgramArg) -> agent_sign_in_copy::AgentThreadLaunchProgram {
    match program {
        ProgramArg::ClaudeCode => agent_sign_in_copy::AgentThreadLaunchProgram::claude_code,
        ProgramArg::Codex => agent_sign_in_copy::AgentThreadLaunchProgram::codex,
    }
}

const fn sources_program_of(
    program: ProgramArg,
) -> agent_sign_in_sources_read::AgentThreadLaunchProgram {
    match program {
        ProgramArg::ClaudeCode => agent_sign_in_sources_read::AgentThreadLaunchProgram::claude_code,
        ProgramArg::Codex => agent_sign_in_sources_read::AgentThreadLaunchProgram::codex,
    }
}

#[derive(Debug, clap::Args)]
pub struct SignInsArgs {
    /// Not used: the command only says where to see the copies.
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _given: Vec<String>,
}

#[derive(Debug, clap::Args)]
pub struct RemoveSignInArgs {
    /// Not used: the command only says where to remove a copy.
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _given: Vec<String>,
}
