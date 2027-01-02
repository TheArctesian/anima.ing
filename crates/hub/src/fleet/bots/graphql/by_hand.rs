//! The K1 root `runBot` (THR-264, THR-276, THR-283; TH193, R-768, R-778): a run by hand
//! that the gates of a trigger decide.

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result};
use uuid::Uuid;

use super::{
    bot_id,
    error::{bad_id, to_graphql},
    types::BotTrigger,
};
use crate::{
    api_errors::{begin, commit, internal, schema_dependency},
    engine::extensions::{self, CODE},
    fleet::{access::Authenticated, bots::runs::run_by_hand, bots::schedule::Nodes, events::Trail},
};

/// `request` is a UUID that the caller makes once for one press of "Run now".
#[derive(InputObject)]
pub(super) struct RunBotInput {
    request: ID,
    bot: ID,
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "BotRunMutation")]
impl Mutation {
    /// Starts one run now, as a trigger of the kind MANUAL; a wait or a refusal is the answer,
    /// not an error. A retry with the same request returns the same trigger. Write.
    #[graphql(guard = "Authenticated")]
    async fn run_bot(&self, ctx: &Context<'_>, input: RunBotInput) -> Result<BotTrigger> {
        let bot = bot_id(&input.bot)?;
        let request: Uuid = input.request.parse().map_err(|_| bad_id("request"))?;
        let nodes = schema_dependency::<Arc<dyn Nodes>>(ctx)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        extensions::require_on(&mut *tx, CODE)
            .await
            .map_err(extensions::Error::into_graphql)?;
        let made = run_by_hand(&mut tx, (bot, request), nodes.as_ref(), trail.now)
            .await
            .map_err(to_graphql)?;
        if let Some(entry) = made.entry {
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(BotTrigger::from(made.trigger))
    }
}
