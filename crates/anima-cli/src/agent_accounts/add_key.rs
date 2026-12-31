//! `anima code account add-key` (THR-344, task TH257): the person gives the hub an API key of an agent
//! program. The key comes from a hidden prompt or from standard input, never from an argument, which
//! other programs of the computer can read; no output or error holds it (CMD-014, LOG-007).

use std::path::Path;

use zeroize::Zeroizing;

use super::{
    documents::{AgentAccountAddKey, agent_account_add_key},
    record, resolve,
};
use crate::{failure::Failure, input, invocation::Invocation, prompt::Prompter};

/// The longest key that the hub takes, and the line end of a pipe.
const LARGEST: usize = 4096 + 2;

#[derive(Debug, clap::Args)]
pub struct AddKeyArgs {
    /// The agent program, such as `claude_code` or `codex`.
    program: String,
    /// The label of the new account: 1 to 40 characters. Without it the hub gives one.
    #[arg(long, conflicts_with = "account")]
    label: Option<String>,
    /// Put the key in the place of the key of this account, by its ID or label.
    #[arg(long)]
    account: Option<String>,
}

impl AddKeyArgs {
    /// Asks, reads the key and gives it to the hub.
    ///
    /// # Errors
    /// [`Failure`] for an account that is not known, a declined question, an input that holds no key, or
    /// the refusal of the hub.
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = match &self.account {
            Some(account) => Some(resolve(&hub, Some(&self.program), account).await?),
            None => None,
        };
        invocation.prompter.confirm(&format!(
            "Keep this key of {} on the hub? Each run of its account uses it, the agent in the run can \
             read it, and the vendor charges for its use. Use a key with a spending limit.",
            self.program
        ))?;
        let key = key(invocation.prompter, invocation.stdin_terminal())?;
        let variables = agent_account_add_key::Variables {
            program: self.program,
            key: key.as_str().to_owned(),
            label: self.label,
            account,
        };
        drop(key);
        let answer = hub.run::<AgentAccountAddKey>(variables).await?;
        invocation
            .output
            .data(&answer.add_hub_agent_account_key, record)
    }
}

fn bad(reason: &str) -> Failure {
    Failure::Input {
        what: "the key".to_owned(),
        reason: reason.to_owned(),
    }
}

/// The key without the line end that a pipe adds.
fn key(prompter: Prompter, terminal: bool) -> Result<Zeroizing<String>, Failure> {
    let text = if terminal {
        prompter.ask_secret("API key", "the key on standard input")?
    } else {
        let bytes = input::read(prompter, Path::new("-"), "the key", LARGEST)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| bad("it is not text"))?;
        Zeroizing::new(text.to_owned())
    };
    match text.trim() {
        "" => Err(bad("standard input held no key")),
        key => Ok(Zeroizing::new(key.to_owned())),
    }
}
