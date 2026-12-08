//! `anima model key` (model-request Section 3.1, task L1-9): read, rotate or revoke the model
//! key that callers send to the model address. No MCP tool does any of it: each returns or
//! changes a secret (MCP-004).

mod change;
pub mod documents;
mod show;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum KeyCommand {
    /// Print the model key, made by the hub at the first request, with its version.
    Show,
    /// Make a new model key. The old key works for one more hour.
    Rotate,
    /// Make a new model key and end the old key at once.
    Revoke,
}

impl KeyCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Show => show::run(invocation).await,
            Self::Rotate => change::rotate(invocation).await,
            Self::Revoke => change::revoke(invocation).await,
        }
    }
}
