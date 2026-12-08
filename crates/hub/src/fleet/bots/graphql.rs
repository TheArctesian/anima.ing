//! The K1 roots of bots of Code that TH189 serves (contracts/schema.graphql; THR-261 to THR-285,
//! R-NEW-codev6f). Each mutation writes its change and its audit entry in one transaction.
//! `runBot` is not served: the run is TH193. The roots of the sign-ins of the hub are
//! [`sign_ins`] (TH204).

mod error;
mod person;
pub mod sign_ins;
mod types;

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
    runner::load::HubLoad,
    trail,
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, pool, schema_dependency},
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

/// Checks the input and what it names (THR-263, THR-264, OD-THR143).
async fn checked(ctx: &Context<'_>, input: BotInput) -> Result<Definition> {
    let definition = definition::check(input.into()).map_err(|refusals| refused(&refusals))?;
    super::verify(pool(ctx)?, &definition)
        .await
        .map_err(to_graphql)?;
    Ok(definition)
}

/// Whether the hub is small, so that a bot on it needs `hubLoad` (THR-290).
fn small_hub(ctx: &Context<'_>) -> Result<bool> {
    Ok(schema_dependency::<HubLoad>(ctx)?.small)
}

/// The cursor of a page of triggers: the time and the ID of its last trigger.
fn cursor(encoded: &str) -> Result<(DateTime<Utc>, Uuid)> {
    let bad = || coded("Not a cursor of this list.", ErrorCode::Validation);
    let (time, id) = encoded.split_once('/').ok_or_else(bad)?;
    Ok((
        time.parse().map_err(|_| bad())?,
        id.parse().map_err(|_| bad())?,
    ))
}

#[derive(Default)]
pub struct Query;

#[Object(name = "BotQuery")]
impl Query {
    /// Each bot of the hub, by name (THR-261). Any token.
    #[graphql(guard = "Authenticated")]
    async fn bots(&self, ctx: &Context<'_>) -> Result<Vec<Bot>> {
        let bots = super::list(pool(ctx)?).await.map_err(to_graphql)?;
        let small = small_hub(ctx)?;
        Ok(bots.into_iter().map(|bot| Bot::shown(bot, small)).collect())
    }

    /// One bot; null when no bot has this ID. Any token.
    #[graphql(guard = "Authenticated")]
    async fn bot(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Bot>> {
        let bot = super::get(pool(ctx)?, bot_id(&id)?)
            .await
            .map_err(to_graphql)?;
        let small = small_hub(ctx)?;
        Ok(bot.map(|bot| Bot::shown(bot, small)))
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
        let first = u8::try_from(first)
            .ok()
            .filter(|first| (1..=100).contains(first))
            .ok_or_else(|| coded("first must be 1 to 100.", ErrorCode::Validation))?;
        let query = TriggerQuery {
            bot: bot.parse().map_err(|_| bad_id("bot"))?,
            outcome,
            first,
            after: after.as_deref().map(cursor).transpose()?,
        };
        let (triggers, has_next_page) = super::triggers(pool(ctx)?, &query)
            .await
            .map_err(to_graphql)?;
        let end_cursor = (triggers.last())
            .map(|last| format!("{}/{}", last.at.to_rfc3339(), Uuid::from(last.id)));
        Ok(BotTriggerPage {
            nodes: triggers.into_iter().map(Into::into).collect(),
            page_info: PageEnd {
                has_next_page,
                end_cursor,
            },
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
        let definition = checked(ctx, input).await?;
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
        Ok(Bot::shown(bot, small_hub(ctx)?))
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
        let definition = checked(ctx, input).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (before, after) = super::change(&mut tx, (id, revision), &definition, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::changed(&before, &after);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(after, small_hub(ctx)?))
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
        Ok(Bot::shown(bot, small_hub(ctx)?))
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
        Ok(Bot::shown(bot, small_hub(ctx)?))
    }

    /// Ends the active run and each of its workers (THR-049, THR-279). Tier confirm. Write.
    #[graphql(guard = "Authenticated")]
    async fn stop_bot(&self, ctx: &Context<'_>, id: ID) -> Result<Bot> {
        let id = bot_id(&id)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let bot = super::stop(&mut tx, id).await.map_err(to_graphql)?;
        let entry = trail::stopped(&bot, None, 0);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, small_hub(ctx)?))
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
    /// R-NEW-codev6i).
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
        Ok(Bot::shown(bot, small_hub(ctx)?))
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
        let load = (hub_load, small_hub(ctx)?);
        let (bot, terms) = super::confirm_terms(&mut tx, (id, revision), load, trail.now)
            .await
            .map_err(to_graphql)?;
        let entry = trail::confirmed(&bot, &terms, hub_load);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(Bot::shown(bot, small_hub(ctx)?))
    }
}
