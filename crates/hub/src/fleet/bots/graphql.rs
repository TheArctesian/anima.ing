//! The K1 roots of bots of Code that TH189 serves (contracts/schema.graphql; THR-261 to THR-285,
//! R-768). Each mutation writes its change and its audit entry in one transaction.
//! `runBot` is [`by_hand`] (TH193), and `botRuns` is [`runs`] (TH234). The accounts of the hub are [`accounts`] (TH255). The roots of the sign-ins of the hub are
//! [`sign_ins`] (TH204), and the sign-in that the hub makes itself is [`hub_sign_in`] (IT-3). `botImportPreview` and `botExport` are [`import`] (TH222).

pub mod accounts;
pub mod by_hand;
mod error;
pub mod hub_sign_in;
pub mod import;
mod person;
pub mod runner;
pub mod runs;
pub mod sign_in_copy;
pub mod sign_ins;
mod this_computer;
mod types;

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use self::{
    error::{bad_id, refused, to_graphql},
    types::{Bot, BotInput, BotTriggerPage},
};
use super::{
    TriggerQuery, askers, definition,
    model::{Definition, TriggerOutcome},
    runner::channel::Link,
    trail,
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{access::Authenticated, events::Trail},
    ids::BotId,
    paging::PageEnd,
};

const ASKERS_REFUSAL: person::Refusal = person::Refusal {
    command_line: "Only the person in the Anima app or a browser can change who may ask a bot.",
    agent: "An AI agent cannot change who may ask a bot. Ask the person.",
};

fn bot_id(id: &ID) -> Result<BotId> {
    id.parse().map_err(|_| bad_id("id"))
}

/// Checks the input and what it names (THR-263, THR-264, OD-THR143). On a one-click hub the place
/// "the hub" becomes the node of the same computer (R-782).
async fn checked(
    ctx: &Context<'_>,
    input: BotInput,
    keeps_account_of: Option<BotId>,
) -> Result<Definition> {
    let definition = definition::check(input.into()).map_err(|refusals| refused(&refusals))?;
    let mut definition = this_computer::placed(ctx, definition).await?;
    if let Some(bot) = keeps_account_of {
        // Not verified: a bot whose account was removed takes the change and stays Broken.
        definition.account = super::accounts::kept(pool(ctx)?, bot, &definition)
            .await
            .map_err(to_graphql)?;
    } else {
        super::accounts::verify(pool(ctx)?, &definition)
            .await
            .map_err(to_graphql)?;
    }
    super::verify(pool(ctx)?, &definition)
        .await
        .map_err(to_graphql)?;
    Ok(definition)
}

/// Whether a bot on the hub needs `hubLoad` (THR-290, K12 Section 9: the size that the runner
/// reports), and the time at which a bot is shown (its next times, TH190).
fn view(ctx: &Context<'_>) -> Result<(bool, DateTime<Utc>)> {
    let small = schema_dependency::<Link>(ctx)?.load_warning();
    Ok((small, schema_dependency::<Arc<dyn Clock>>(ctx)?.now()))
}

/// `first` of a page: 1 to 100.
fn page_size(first: i32) -> Result<u8> {
    u8::try_from(first)
        .ok()
        .filter(|first| (1..=100).contains(first))
        .ok_or_else(|| coded("first must be 1 to 100.", ErrorCode::Validation))
}

/// The end of a page whose last row has this time and this ID.
fn page_end(last: Option<(DateTime<Utc>, Uuid)>, has_next_page: bool) -> PageEnd {
    PageEnd {
        has_next_page,
        end_cursor: last.map(|(at, id)| format!("{}/{id}", at.to_rfc3339())),
    }
}

/// The cursor of a page of triggers or runs: the time and the ID of its last row.
fn cursor(encoded: &str) -> Result<(DateTime<Utc>, Uuid)> {
    let bad = || coded("Not a cursor of this list.", ErrorCode::Validation);
    let (time, id) = encoded.split_once('/').ok_or_else(bad)?;
    Ok((
        time.parse().map_err(|_| bad())?,
        id.parse().map_err(|_| bad())?,
    ))
}

/// Each query root of bots, merged once for the schema.
#[derive(async_graphql::MergedObject, Default)]
pub struct Queries(
    Query,
    accounts::Query,
    import::Query,
    runner::Query,
    runs::Query,
    sign_ins::Query,
    sign_in_copy::Query,
);

#[derive(Default)]
pub struct Query;

#[Object(name = "BotQuery")]
impl Query {
    /// Each bot of the hub, by name (THR-261). Any token.
    #[graphql(guard = "Authenticated")]
    async fn bots(&self, ctx: &Context<'_>) -> Result<Vec<Bot>> {
        let bots = super::list(pool(ctx)?).await.map_err(to_graphql)?;
        let view = view(ctx)?;
        Ok(bots.into_iter().map(|bot| Bot::shown(bot, view)).collect())
    }

    /// One bot; null when no bot has this ID. Any token.
    #[graphql(guard = "Authenticated")]
    async fn bot(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Bot>> {
        let bot = super::get(pool(ctx)?, bot_id(&id)?)
            .await
            .map_err(to_graphql)?;
        let view = view(ctx)?;
        Ok(bot.map(|bot| Bot::shown(bot, view)))
    }

    /// What each trigger of one bot did, newest first (THR-277, THR-280). Any token.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn bot_triggers(
        &self,
        ctx: &Context<'_>,
        bot: ID,
        outcome: Option<TriggerOutcome>,
        #[graphql(default = 20)] first: i32,
        after: Option<String>,
    ) -> Result<BotTriggerPage> {
        let query = TriggerQuery {
            bot: bot.parse().map_err(|_| bad_id("bot"))?,
            outcome,
            first: page_size(first)?,
            after: after.as_deref().map(cursor).transpose()?,
        };
        let (triggers, has_next_page) = super::triggers(pool(ctx)?, &query)
            .await
            .map_err(to_graphql)?;
        let last = triggers.last().map(|last| (last.at, last.id.into()));
        Ok(BotTriggerPage {
            nodes: triggers.into_iter().map(Into::into).collect(),
            page_info: page_end(last, has_next_page),
        })
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "BotMutation")]
impl Mutation {
    /// Makes a bot (THR-261 to THR-263). Write.
    #[graphql(guard = "Authenticated")]
    async fn make_bot(&self, ctx: &Context<'_>, input: BotInput) -> Result<Bot> {
        let definition = checked(ctx, input, None).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let bot = super::make(&mut tx, &definition, trail.now)
            .await
            .map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::made(&bot))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }

    /// Replaces the definition at `revision`, and clears the confirmation (OD-THR142 C). Write.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn change_bot(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        input: BotInput,
    ) -> Result<Bot> {
        let id = bot_id(&id)?;
        let left_out = input.account.is_undefined();
        let definition = checked(ctx, input, left_out.then_some(id)).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (before, after) = super::change(&mut tx, (id, revision), &definition, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::changed(&before, &after);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(after, view(ctx)?))
    }

    /// Stops new runs (THR-279). Write.
    #[graphql(guard = "Authenticated")]
    async fn pause_bot(&self, ctx: &Context<'_>, id: ID) -> Result<Bot> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (bot, _) = super::set_paused(&mut tx, id, true, trail.now)
            .await
            .map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::paused(&bot))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }

    /// Permits new runs again; starts no run for a trigger of the pause (THR-279). Write.
    #[graphql(guard = "Authenticated")]
    async fn resume_bot(&self, ctx: &Context<'_>, id: ID) -> Result<Bot> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (bot, skipped) = super::set_paused(&mut tx, id, false, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::resumed(&bot, skipped);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }

    /// Ends the active run and each of its workers (THR-049, THR-279). Tier confirm. Write.
    #[graphql(guard = "Authenticated")]
    async fn stop_bot(&self, ctx: &Context<'_>, id: ID) -> Result<Bot> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let link = schema_dependency::<Link>(ctx)?;
        let (bot, run) = super::stop(&mut tx, id, link, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::stopped(&bot, run, 0);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }

    /// Deletes the record of a bot; `confirm` is its name (MCP-007). Tier name. Write.
    #[graphql(guard = "Authenticated")]
    async fn delete_bot(&self, ctx: &Context<'_>, id: ID, confirm: String) -> Result<ID> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let bot = super::delete(&mut tx, id, &confirm)
            .await
            .map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::deleted(&bot))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(ID(bot.id.to_string()))
    }

    /// Replaces "Who may ask" (THR-268). Person only, in the app or a browser: never an API key,
    /// a token of the command line or a request that declares an AI agent (THR-262, MCP-005,
    /// R-771).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn set_bot_askers(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        accounts: Vec<ID>,
    ) -> Result<Bot> {
        person::in_app(ctx, &ASKERS_REFUSAL)?;
        let id = bot_id(&id)?;
        let accounts: Vec<String> = accounts.into_iter().map(|account| account.0).collect();
        let accounts = askers::parse(&accounts).map_err(|refusal| refused(&[refusal]))?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (bot, added, removed) =
            super::set_askers(&mut tx, (id, revision), &accounts, trail.now)
                .await
                .map_err(to_graphql)?;
        let entry = trail::askers_set(&bot, (&added, &removed));
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }

    /// The confirmation before the first run (THR-273), by any write token (OD-THR141 B).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn confirm_bot_terms(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        #[graphql(default = false)] hub_load: bool,
    ) -> Result<Bot> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let load = (hub_load, view(ctx)?.0);
        let (bot, terms) = super::confirm_terms(&mut tx, (id, revision), load, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::confirmed(&bot, &terms, hub_load);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, view(ctx)?))
    }
}
