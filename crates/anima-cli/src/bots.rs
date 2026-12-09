//! `anima code bot`: the bots of Code that the hub keeps (THR-261 to THR-285, CMD-030, CMD-031).
//! `run` starts one run by hand (TH193); the MCP tools are in `mcp/tools/bots`. "Who may ask" and
//! the copies of sign-ins on the hub (TH204) are for the person in the Anima app or a browser only
//! (R-771): their commands say so and send nothing, and they have no MCP tool (MCP-004,
//! MCP-005). The copy of a sign-in from a node and the read of its sources (TH207) take the
//! command-line token too (R-771), and have no MCP tool either.
//! `anima code runner` (TH215) reads the runner of the hub that runs the bots.

pub mod definition;
pub mod documents;
pub mod in_app;
pub mod read;
pub mod render;
pub mod runner;
pub mod sign_ins;
pub mod state;

pub use runner::RunnerArgs;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum BotCommand {
    /// List the bots.
    List(read::ListArgs),
    /// Show one bot, with its instructions.
    #[command(visible_alias = "show")]
    Get(read::GetArgs),
    /// What each trigger of one bot did, newest first.
    Triggers(read::TriggersArgs),
    /// The runs of one bot: the triggers that started one, each with its thread.
    Runs(read::RunsArgs),
    /// Make a bot. It waits until its terms are confirmed.
    Make(definition::MakeArgs),
    /// Change a bot; flags you leave out keep their value. It clears the confirmation.
    Change(definition::ChangeArgs),
    /// Start one run of a bot now; the gates of a trigger apply.
    Run(state::RunArgs),
    /// Stop new runs of a bot; an active run continues.
    Pause(state::BotArgs),
    /// Permit new runs of a bot again.
    Resume(state::BotArgs),
    /// End the active run of a bot and each of its workers.
    Stop(state::BotArgs),
    /// Delete a bot; type its name to confirm.
    Delete(state::DeleteArgs),
    /// Who may ask a bot: only the Anima app or a browser changes it.
    Askers(state::AskersArgs),
    /// Confirm the terms of a bot before its first run, and after each change.
    Confirm(state::ConfirmArgs),
    /// The copies of sign-ins on the hub: only the Anima app or a browser shows them.
    SignIns(sign_ins::SignInsArgs),
    /// A copy of a sign-in on the hub: only the Anima app or a browser removes it.
    RemoveSignIn(sign_ins::RemoveSignInArgs),
    /// Copy the sign-in of a program from a node to the hub, for the bots that run on the hub.
    CopySignIn(sign_ins::CopySignInArgs),
    /// For each node and program: the sign-in state and whether the hub can copy it.
    SignInSources(sign_ins::SignInSourcesArgs),
}

impl BotCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown bot, a refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Get(args) => args.run(invocation).await,
            Self::Triggers(args) => args.run(invocation).await,
            Self::Runs(args) => args.run(invocation).await,
            Self::Make(args) => args.run(invocation).await,
            Self::Change(args) => args.run(invocation).await,
            Self::Run(args) => args.run(invocation).await,
            Self::Pause(args) => args.pause(invocation).await,
            Self::Resume(args) => args.resume(invocation).await,
            Self::Stop(args) => args.stop(invocation).await,
            Self::Delete(args) => args.run(invocation).await,
            Self::Askers(_) => Err(in_app::refused("change who may ask a bot")),
            Self::Confirm(args) => args.run(invocation).await,
            Self::SignIns(_) => Err(in_app::refused("see the copies of the sign-ins on the hub")),
            Self::RemoveSignIn(_) => Err(in_app::refused("remove a copy of a sign-in on the hub")),
            Self::CopySignIn(args) => args.run(invocation).await,
            Self::SignInSources(args) => args.run(invocation).await,
        }
    }
}
