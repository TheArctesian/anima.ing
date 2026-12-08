//! `anima code bot list`, `get`, `triggers` and `runs`, and the lookup of a bot by its ID or name.

use super::documents::{BotGet, BotList, BotTriggers, bot_get, bot_list, bot_triggers};
use super::render;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;

/// One bot as `bots` lists it.
pub type Listed = bot_list::BotListBots;
/// One bot with its whole definition, as `bot` returns it.
pub type Full = bot_get::BotGetBot;

#[derive(Debug, clap::Args)]
pub struct ListArgs;

impl ListArgs {
    /// Prints the bots as a table or, with `--json`, as K1 `[Bot]`.
    ///
    /// # Errors
    /// The hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let bots = hub.run::<BotList>(bot_list::Variables).await?.bots;
        invocation.output.data(&bots, |bots| render::bots(bots))
    }
}

/// The bot with this ID or exact name.
///
/// # Errors
/// [`Failure::NotFound`] when no bot has it; the hub's refusal.
pub async fn find(hub: &Hub, bot: &str) -> Result<Listed, Failure> {
    let bots = hub.run::<BotList>(bot_list::Variables).await?.bots;
    bots.into_iter()
        .find(|candidate| candidate.id == bot || candidate.name == bot)
        .ok_or_else(|| Failure::NotFound {
            message: format!("No bot has the ID or name {bot}."),
            hint: Some(Hint::run("anima code bot list")),
        })
}

/// The whole bot with this ID or exact name.
///
/// # Errors
/// As [`find`].
pub async fn full(hub: &Hub, bot: &str) -> Result<Full, Failure> {
    let id = find(hub, bot).await?.id;
    hub.run::<BotGet>(bot_get::Variables { id })
        .await?
        .bot
        .ok_or_else(|| Failure::NotFound {
            message: format!("The bot {bot} was deleted."),
            hint: Some(Hint::run("anima code bot list")),
        })
}

#[derive(Debug, clap::Args)]
pub struct GetArgs {
    /// The bot's ID or name.
    bot: String,
}

impl GetArgs {
    /// Prints the whole bot, with its instructions.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let bot = full(&hub, &self.bot).await?;
        invocation.output.data(&bot, render::bot)
    }
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum OutcomeArg {
    Started,
    Waiting,
    Skipped,
    Refused,
}

#[derive(Debug, clap::Args)]
pub struct TriggersArgs {
    /// The bot's ID or name.
    bot: String,
    /// Only the triggers with this outcome.
    #[arg(long, value_enum)]
    outcome: Option<OutcomeArg>,
    /// How many triggers, 1 to 100.
    #[arg(long, default_value_t = 20)]
    first: i64,
    /// The cursor that the page before printed.
    #[arg(long)]
    after: Option<String>,
}

impl TriggersArgs {
    /// Prints one page of triggers, newest first, and the cursor of the next page.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let outcome = self.outcome.map(|outcome| match outcome {
            OutcomeArg::Started => bot_triggers::BotTriggerOutcome::STARTED,
            OutcomeArg::Waiting => bot_triggers::BotTriggerOutcome::WAITING,
            OutcomeArg::Skipped => bot_triggers::BotTriggerOutcome::SKIPPED,
            OutcomeArg::Refused => bot_triggers::BotTriggerOutcome::REFUSED,
        });
        let query = TriggerQuery {
            bot: self.bot,
            outcome,
            first: self.first,
            after: self.after,
        };
        print_triggers(invocation, query).await
    }
}

#[derive(Debug, clap::Args)]
pub struct RunsArgs {
    /// The bot's ID or name.
    bot: String,
    /// How many runs, 1 to 100.
    #[arg(long, default_value_t = 20)]
    first: i64,
    /// The cursor that the page before printed.
    #[arg(long)]
    after: Option<String>,
}

impl RunsArgs {
    /// Prints the triggers that started a run, newest first, each with the thread of its run.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let query = TriggerQuery {
            bot: self.bot,
            outcome: Some(bot_triggers::BotTriggerOutcome::STARTED),
            first: self.first,
            after: self.after,
        };
        print_triggers(invocation, query).await
    }
}

/// One page of triggers to read: the bot as named, and the K1 filters.
struct TriggerQuery {
    bot: String,
    outcome: Option<bot_triggers::BotTriggerOutcome>,
    first: i64,
    after: Option<String>,
}

async fn print_triggers(invocation: &Invocation, query: TriggerQuery) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let variables = bot_triggers::Variables {
        bot: find(&hub, &query.bot).await?.id,
        outcome: query.outcome,
        first: query.first,
        after: query.after,
    };
    let page = hub.run::<BotTriggers>(variables).await?.bot_triggers;
    if let Some(cursor) = page.page_info.end_cursor.as_deref()
        && page.page_info.has_next_page
    {
        invocation.output.note(&format!("More: --after {cursor}"));
    }
    invocation
        .output
        .data(&page, |page| render::triggers(&page.nodes))
}
