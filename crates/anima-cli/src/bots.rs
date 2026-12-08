//! `anima code bot`: the bots of Code that the hub keeps (THR-261 to THR-285, CMD-030, CMD-031).
//! `run` comes with its hub task (TH193); the MCP tools are in `mcp/tools/bots`. The copies of
//! sign-ins on the hub (TH204) have commands and no MCP tool (MCP-004). `anima code runner` (TH215)
//! reads the runner of the hub that runs the bots.

pub mod definition;
pub mod documents;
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
    /// Stop new runs of a bot; an active run continues.
    Pause(state::BotArgs),
    /// Permit new runs of a bot again.
    Resume(state::BotArgs),
    /// End the active run of a bot and each of its workers.
    Stop(state::BotArgs),
    /// Delete a bot; type its name to confirm.
    Delete(state::DeleteArgs),
    /// Replace the GitHub accounts that may ask a bot (login token only).
    Askers(state::AskersArgs),
    /// Confirm the terms of a bot before its first run, and after each change.
    Confirm(state::ConfirmArgs),
    /// The copies of sign-ins that the hub keeps for its bots (login token only).
    SignIns(sign_ins::SignInsArgs),
    /// Delete the copy of the sign-in of one program on the hub (login token only).
    RemoveSignIn(sign_ins::RemoveSignInArgs),
}

impl BotCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown bot, a refusal or a missing token.
    #[expect(
        clippy::cognitive_complexity,
        reason = "a flat dispatch with one arm for each subcommand"
    )]
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Get(args) => args.run(invocation).await,
            Self::Triggers(args) => args.run(invocation).await,
            Self::Runs(args) => args.run(invocation).await,
            Self::Make(args) => args.run(invocation).await,
            Self::Change(args) => args.run(invocation).await,
            Self::Pause(args) => args.pause(invocation).await,
            Self::Resume(args) => args.resume(invocation).await,
            Self::Stop(args) => args.stop(invocation).await,
            Self::Delete(args) => args.run(invocation).await,
            Self::Askers(args) => args.run(invocation).await,
            Self::Confirm(args) => args.run(invocation).await,
            Self::SignIns(args) => args.run(invocation).await,
            Self::RemoveSignIn(args) => args.run(invocation).await,
        }
    }
}
