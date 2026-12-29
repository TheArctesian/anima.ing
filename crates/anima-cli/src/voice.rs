//! `anima voice`: voice control on this computer. The person at the machine decides, not the hub, so these commands
//! ask the daemon program beside `anima` and never the hub (VOC-001, VOC-022).

mod models;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum VoiceCommand {
    /// The models that this computer keeps loaded for voice control (on, off, show).
    Models {
        #[command(subcommand)]
        command: models::ModelsCommand,
    },
}

impl VoiceCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] when the daemon program is not there or refuses.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Models { command } => command.run(invocation).await,
        }
    }
}
