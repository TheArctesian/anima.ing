//! `anima code stream`: the workstreams of Code that the hub keeps (WKS-001 to WKS-010, WKS-022 to
//! WKS-024; CMD-030, CMD-031). Only the person changes one: the hub refuses an API key and a
//! request that declares an AI agent, so the MCP tools `anima_workstream_list` and
//! `anima_workstream_get` only read (`mcp/tools/bots/workstreams`).

pub mod definition;
pub mod documents;
pub mod pieces;
pub mod questions;
pub mod read;
pub mod render;
pub mod scope;
pub mod state;
pub mod tell;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum StreamCommand {
    /// List the workstreams, the ones that wait for you first.
    List(read::ListArgs),
    /// Show one workstream: its brief, its pieces and its decisions.
    #[command(visible_alias = "show")]
    Get(read::GetArgs),
    /// Make a workstream. The default level, full-auto, shows its projects and branches and asks.
    Make(definition::MakeArgs),
    /// Change a workstream; flags you leave out keep their value.
    Change(definition::ChangeArgs),
    /// Pause a workstream. Agents that work continue; `stop` ends them.
    Pause(state::StreamArgs),
    /// Make a paused or finished workstream active again.
    Resume(state::StreamArgs),
    /// Say that a workstream is finished.
    Finish(state::StreamArgs),
    /// Stop everything: pause the workstream and end each agent that Anima.ing started for it. A
    /// computer that is off gets the stop when it is back. Agents that one of them started itself
    /// end too; on a computer with an older Anima.ing they continue, and the answer names them.
    Stop(state::StreamArgs),
    /// Delete the record of a workstream; type its name to confirm. Threads, branches and pull
    /// requests stay.
    Delete(state::DeleteArgs),
    /// The pieces of work: add, accept, drop, done, order and link.
    Piece {
        #[command(subcommand)]
        command: pieces::PieceCommand,
    },
    /// Answer an open question, or change a decision.
    Decide(questions::DecideArgs),
    /// Write to the lead: its next run gets the text.
    Tell(tell::TellArgs),
}

impl StreamCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown workstream, a refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Get(args) => args.run(invocation).await,
            Self::Make(args) => args.run(invocation).await,
            Self::Change(args) => args.run(invocation).await,
            Self::Pause(args) => args.pause(invocation).await,
            Self::Resume(args) => args.resume(invocation).await,
            Self::Finish(args) => args.finish(invocation).await,
            Self::Stop(args) => args.stop(invocation).await,
            Self::Delete(args) => args.run(invocation).await,
            Self::Piece { command } => command.run(invocation).await,
            Self::Decide(args) => args.run(invocation).await,
            Self::Tell(args) => args.run(invocation).await,
        }
    }
}
