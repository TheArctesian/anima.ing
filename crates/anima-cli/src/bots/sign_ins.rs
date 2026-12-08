//! `anima code bot sign-ins` and `remove-sign-in`: the copies of the sign-ins of agent programs
//! that the hub keeps for its bots (THR-264, task TH204). Login token only; no MCP tool, as they
//! name the place of a secret (MCP-004). The copy itself never comes through here.

use super::definition::choices::ProgramArg;
use super::documents::{BotSignInRemove, BotSignIns, bot_sign_in_remove, bot_sign_ins};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Args)]
pub struct SignInsArgs {}

impl SignInsArgs {
    /// Lists each copy: the program, the node that it came from and the time.
    ///
    /// # Errors
    /// The hub's refusal (FORBIDDEN for an API key or an AI agent) or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let answer = hub.run::<BotSignIns>(bot_sign_ins::Variables).await?;
        invocation
            .output
            .data(&answer.hub_agent_sign_ins, |copies| {
                let mut table = Table::new(vec!["PROGRAM", "FROM NODE", "COPIED AT"]);
                for copy in copies {
                    let copy = serde_json::to_value(copy).unwrap_or_default();
                    let field = |name: &str| copy[name].as_str().unwrap_or("-").to_owned();
                    table.row(vec![
                        field("program").into(),
                        field("deviceId").into(),
                        field("copiedAt").into(),
                    ]);
                }
                table
            })
    }
}

#[derive(Debug, clap::Args)]
pub struct RemoveSignInArgs {
    /// The program whose copy the hub deletes.
    #[arg(value_enum)]
    program: ProgramArg,
}

impl RemoveSignInArgs {
    /// Deletes the copy of one program after a question (tier confirm); each bot of that program
    /// on the hub is then Broken until a new copy.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--yes` is not set; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let word = self.program.k1();
        let question = format!(
            "Delete the copy of the sign-in of {word} on the hub? Each bot of {word} on the hub stops."
        );
        invocation.prompter.confirm(&question)?;
        let program = match self.program {
            ProgramArg::ClaudeCode => bot_sign_in_remove::AgentThreadLaunchProgram::claude_code,
            ProgramArg::Codex => bot_sign_in_remove::AgentThreadLaunchProgram::codex,
        };
        let answer = hub
            .run::<BotSignInRemove>(bot_sign_in_remove::Variables { program })
            .await?;
        invocation
            .output
            .data(&answer.remove_hub_agent_sign_in, |removed| {
                let mut table = Table::record();
                let text = if *removed {
                    "deleted"
                } else {
                    "the hub held none"
                };
                table.pair("Copy", text);
                table
            })
    }
}
