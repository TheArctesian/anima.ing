//! `anima code bot pause`, `resume`, `stop`, `delete`, `askers` and `confirm`: the changes of a
//! bot that are not its definition.

use super::documents::{
    BotAskers, BotConfirm, BotDelete, BotPause, BotResume, BotStop, bot_askers, bot_confirm,
    bot_delete, bot_pause, bot_resume, bot_stop,
};
use super::read::{find, full};
use super::render;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Args)]
pub struct BotArgs {
    /// The bot's ID or name.
    bot: String,
}

impl BotArgs {
    /// Stops new runs; an active run continues.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; the hub's refusal.
    pub async fn pause(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = find(&hub, &self.bot).await?.id;
        let answer = hub.run::<BotPause>(bot_pause::Variables { id }).await?;
        invocation.output.data(&answer.pause_bot, render::bot)
    }

    /// Permits new runs again.
    ///
    /// # Errors
    /// As [`BotArgs::pause`].
    pub async fn resume(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = find(&hub, &self.bot).await?.id;
        let answer = hub.run::<BotResume>(bot_resume::Variables { id }).await?;
        invocation.output.data(&answer.resume_bot, render::bot)
    }

    /// Ends the active run, after a question (tier confirm, UI-033).
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--yes` is not set; as [`BotArgs::pause`].
    pub async fn stop(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let bot = find(&hub, &self.bot).await?;
        let question = format!(
            "Stop the active run of bot {} and each of its workers?",
            bot.name
        );
        invocation.prompter.confirm(&question)?;
        let answer = hub
            .run::<BotStop>(bot_stop::Variables { id: bot.id })
            .await?;
        invocation.output.data(&answer.stop_bot, render::bot)
    }
}

#[derive(Debug, clap::Args)]
pub struct DeleteArgs {
    /// The bot's ID or name.
    bot: String,
    /// The name of the bot, typed again (MCP-007); asked for when left out.
    #[arg(long)]
    confirm: Option<String>,
}

impl DeleteArgs {
    /// Deletes the record of the bot; the threads of its runs stay.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--confirm` is not set; the hub's refusal
    /// (VALIDATION for a name that is not the bot's, CONFLICT while a run is active).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let bot = find(&hub, &self.bot).await?;
        let confirm = match self.confirm {
            Some(name) => name,
            None => invocation.prompter.ask(
                &format!("Type the name of bot {} to delete it", bot.name),
                "--confirm",
            )?,
        };
        let variables = bot_delete::Variables {
            id: bot.id,
            confirm,
        };
        let answer = hub.run::<BotDelete>(variables).await?;
        invocation.output.data(&answer.delete_bot, |id| {
            let mut table = Table::record();
            table.pair("Deleted", id.as_str());
            table
        })
    }
}

#[derive(Debug, clap::Args)]
pub struct AskersArgs {
    /// The bot's ID or name.
    bot: String,
    /// The numeric GitHub account IDs that may ask the bot; replaces the list.
    accounts: Vec<String>,
    /// Nobody may ask the bot.
    #[arg(long, conflicts_with = "accounts")]
    none: bool,
}

impl AskersArgs {
    /// Replaces "Who may ask" (login token only: never an API key or an AI agent, THR-268).
    ///
    /// # Errors
    /// [`Failure::Usage`] with neither accounts nor `--none`; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.accounts.is_empty() && !self.none {
            return Err(Failure::Usage {
                message: "Give the account IDs, or --none.".to_owned(),
                hint: Some(crate::failure::Hint::run("anima code bot askers --help")),
            });
        }
        let hub = invocation.hub()?;
        let bot = find(&hub, &self.bot).await?;
        let variables = bot_askers::Variables {
            id: bot.id,
            revision: bot.revision,
            accounts: self.accounts,
        };
        let answer = hub.run::<BotAskers>(variables).await?;
        invocation.output.data(&answer.set_bot_askers, render::bot)
    }
}

#[derive(Debug, clap::Args)]
pub struct ConfirmArgs {
    /// The bot's ID or name.
    bot: String,
    /// Confirm that a run on the hub uses the processor and the memory of the hub.
    #[arg(long)]
    hub_load: bool,
}

impl ConfirmArgs {
    /// Confirms the terms of the revision that it shows (THR-273), after a question.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask and `--yes` is not set; the hub's refusal
    /// (CONFLICT when the bot changed, VALIDATION when `--hub-load` is needed).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let bot = full(&hub, &self.bot).await?;
        let place = bot.place.device_id.as_deref().map_or_else(
            || "the hub".to_owned(),
            |device| {
                format!(
                    "node {device}, folder {}",
                    bot.place.folder.as_deref().unwrap_or("-")
                )
            },
        );
        let question = format!(
            "Bot {} runs {:?} on {place} with full access, revision {}. Confirm its terms?",
            bot.name, bot.program, bot.revision
        );
        invocation.prompter.confirm(&question)?;
        let variables = bot_confirm::Variables {
            id: bot.id,
            revision: bot.revision,
            hub_load: self.hub_load,
        };
        let answer = hub.run::<BotConfirm>(variables).await?;
        invocation
            .output
            .data(&answer.confirm_bot_terms, render::bot)
    }
}
