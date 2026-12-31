//! The copies of the sign-ins of agent programs that the hub keeps for its bots (THR-264).
//! `copy-sign-in` and `sign-in-sources` (task TH207, K8 Section 14, R-770) take a login, browser
//! or command-line token. `sign-ins` and `remove-sign-in` (task TH204) are for the person in the
//! Anima app or a browser only (R-771): they send nothing and say so. `sign-in` (IT-3) prints the
//! address of the page where the person signs the hub in, and starts nothing. None has an MCP tool: they
//! name the place of a secret or move it (MCP-004, THR-281).

use super::definition::choices::ProgramArg;
use super::documents::{
    AgentSignInCopy, AgentSignInSourcesRead, agent_sign_in_copy, agent_sign_in_sources_read,
};
use super::in_app;
use crate::agent_accounts::resolve as resolve_account;
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Cell, Table};

type Source = agent_sign_in_sources_read::AgentSignInSourcesReadAgentSignInSources;

/// The commands of `anima code bot` about the sign-ins that the bots of the hub use.
#[derive(Debug, clap::Subcommand)]
pub enum SignInCommand {
    /// The copies of sign-ins on the hub: only the Anima app or a browser shows them.
    SignIns(SignInsArgs),
    /// A copy of a sign-in on the hub: only the Anima app or a browser removes it.
    RemoveSignIn(RemoveSignInArgs),
    /// Copy the sign-in of a program from a node to the hub, for the bots that run on the hub.
    CopySignIn(CopySignInArgs),
    /// Where to sign the hub in to a program: prints the address of the Integrations page.
    SignIn(SignInArgs),
    /// For each node and program: the sign-in state and whether the hub can copy it.
    SignInSources(SignInSourcesArgs),
}

impl SignInCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a command that only the Anima app or a browser runs, an unknown node, a
    /// refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::SignIns(_) => Err(in_app::refused("see the copies of the sign-ins on the hub")),
            Self::RemoveSignIn(_) => Err(in_app::refused("remove a copy of a sign-in on the hub")),
            Self::CopySignIn(args) => args.run(invocation).await,
            Self::SignIn(args) => args.run(invocation),
            Self::SignInSources(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct CopySignInArgs {
    /// The agent program whose sign-in the hub copies.
    #[arg(long, value_enum)]
    program: ProgramArg,
    /// The node, by ID or name, on which the person is signed in.
    #[arg(long)]
    from: String,
    /// Give the copy to this account of the program, by ID or label; left out, the default one.
    #[arg(long)]
    account: Option<String>,
    /// Add an account with this label for the copy.
    #[arg(long, conflicts_with = "account")]
    label: Option<String>,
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
        let account = match &self.account {
            Some(account) => Some(resolve_account(&hub, Some(program), account).await?),
            None => None,
        };
        let users = match (&self.account, &self.label) {
            (Some(account), _) => format!("Each bot of the account {account} will use it."),
            (None, Some(label)) => format!("It becomes the account {label}."),
            (None, None) => {
                format!("Each bot on the hub with {program} that names no account will use it.")
            }
        };
        invocation.prompter.confirm(&format!(
            "Copy the sign-in of {program} from {} to the hub? {users}",
            self.from
        ))?;
        let variables = agent_sign_in_copy::Variables {
            program: program_of(self.program),
            device,
            account,
            label: self.label,
        };
        let copied = hub.run::<AgentSignInCopy>(variables).await?;
        invocation
            .output
            .data(&copied.copy_agent_sign_in_to_hub, |copied| {
                let mut table = Table::record();
                table.pair("Program", program);
                table.pair(
                    "Copied from",
                    copied.device_id.as_deref().unwrap_or("the hub itself"),
                );
                table.pair("Copied at", copied.copied_at.as_str());
                table
            })
    }
}

#[derive(Debug, clap::Args)]
pub struct SignInArgs {
    /// The agent program that the hub signs in to.
    #[arg(value_enum)]
    program: ProgramArg,
}

/// Where the person signs the hub in to a program.
#[derive(Debug, serde::Serialize)]
struct SignInPage {
    program: &'static str,
    page: String,
}

impl SignInArgs {
    /// Prints the address of the Integrations page. It sends nothing: only the person in the app
    /// or a browser starts a sign-in (R-771), and no code passes through a command.
    ///
    /// # Errors
    /// [`Failure`] when no hub is set.
    pub fn run(&self, invocation: &Invocation) -> Result<(), Failure> {
        let page = SignInPage {
            program: self.program.k1(),
            page: format!(
                "{}/settings#settings-integrations",
                invocation.origin()?.as_text()
            ),
        };
        invocation.output.data(&page, |page| {
            let mut table = Table::record();
            table.pair("Program", page.program);
            table.pair("Open", page.page.as_str());
            table.pair("Then", "Press Sign in, in the Anima app or a browser.");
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
